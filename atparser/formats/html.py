"""Reader for HTML and Markdown."""
import os
import re
import unicodedata
from collections import Counter

from lxml import etree, html as LH

from .. import fcache as _fc
from .. import numfmt, postable, svgpic
from . import csscount
from .hwpx import _clean
import re as _re_hoist
_rx1 = _re_hoist.compile('[가-힣]{2,}')
_rx2 = _re_hoist.compile('(^|\\s)(blind|sr-only|sr_only|screen-reader-text|screen_reader|visually-hidden|visuallyhidden|hidden|hide|offscreen|skip|skipnav|skip-link|a11y-hidden|ir|accessibility|tooltip|tooltip-text)(\\s|$)', 2)
_rx3 = _re_hoist.compile('(^|\\s)[a-z0-9]+(?:[-_][a-z0-9]+)*[-_](sr-only|sr_only|visually-hidden|visuallyhidden|screen-reader-text|screen-reader-only)(\\s|$)', 2)
_rx4 = _re_hoist.compile('(^|\\s)(blind|sr-only|sr_only|screen-reader-text|screen_reader|visually-hidden|visuallyhidden|skip|skipnav|skip-link|a11y-hidden|offscreen)(\\s|$)', 2)
_rx5 = _re_hoist.compile('(^|\\s)(sound[_-]only|screen[_-]out|sound[_-]hidden)(\\s|$)', 2)
_rx6 = _re_hoist.compile('[ \\t\\r\\f\\v\\u00a0]+')
_rx7 = _re_hoist.compile(' *\\n *')
_rx8 = _re_hoist.compile('(^|\\s)(modal|modal-dialog|modal-content|mfp-hide|remodal|cookie-?(notice|banner|bar|consent|law|policy)|cookies?-?(notice|banner|bar)|cc-(window|banner)|cmplz-cookiebanner|gdpr-?(banner|notice|popup|consent)|onetrust-consent-sdk|osano-cm-window)(\\s|$)', 2)
_rx9 = _re_hoist.compile('(^|\\s)ir(\\s|$)')
_rx10 = _re_hoist.compile('(^|\\s)(blind|sr-only|sr_only|hidden|hide|offscreen|skip|accessibility|tooltip)(\\s|$)', 2)
_rx11 = _re_hoist.compile('/\\*.*?\\*/', 16)
_rx12 = _re_hoist.compile('(?:^|(?<=[{}]))([^{}]+)\\{([^{}]*)\\}')
_rx13 = _re_hoist.compile('font-size\\s*:\\s*([\\d.]+)\\s*(pt|px|em|rem|%)?')
_rx14 = _re_hoist.compile('font-size\\s*:\\s*(xx-large|x-large|large|larger|medium|small|x-small)')
_rx15 = _re_hoist.compile('^(-?[\\d.]+)\\s*(in|pt|px|em|rem|cm|mm)?$')
_rx16 = _re_hoist.compile('text-indent\\s*:\\s*([^;]+)')
_rx17 = _re_hoist.compile('margin-left\\s*:\\s*([^;]+)')
_rx18 = _re_hoist.compile('(?<![-\\w])margin\\s*:\\s*([^;]+)')
_rx19 = _re_hoist.compile('font-weight\\s*:\\s*(bold|bolder|\\d+)')
_rx20 = _re_hoist.compile('^[\\w./\\\\-]+\\.(png|jpe?g|gif|bmp|svg|webp|tiff?|emf|wmf)$', 2)
_rx21 = _re_hoist.compile('^(?:\\(?[0-9A-Za-z]{1,3}\\)|\\(?[0-9A-Za-z\\uac00-\\ud7a3]{1,3}\\.|\\d+(?:\\.\\d+)+\\.?|[\\u2022\\u00b7\\u25aa\\u25a0\\u25cb\\u25cf\\u25e6\\u2013-])$')
_rx22 = _re_hoist.compile('^\\W*\\[?(\\d{1,4})\\]?\\s*[.)]?\\W*$')
_rx23 = _re_hoist.compile('\\s+')
_rx24 = _re_hoist.compile('\\(?\\s*[\\w.\\-\\u2013,]{1,10}\\s*\\)?')
_rx25 = _re_hoist.compile('mailto:\\s*(\\?.*)?', 2)
_rx26 = _re_hoist.compile('[ \\t\\r\\f\\v\xa0]+')
_rx27 = _re_hoist.compile('[\\s\\[\\]()]')
_rx28 = _re_hoist.compile('^\\[?\\^?(\\w{1,4})\\]?[.):]?\\s+')
_rx29 = _re_hoist.compile('^[-\\u2022\\u00b7\\u2219\\u25aa*]\\s+(?=\\S)')
_rx30 = _re_hoist.compile('^(?:[\\u2022\\u00b7\\u2219\\u25aa\\u25cf\\u25e6\\u2023]|-(?=\\s)|\\*(?=\\s))\\s*(?=\\S)')
_rx31 = _re_hoist.compile('\\s*[\\uE000\\uE003]([^\\uE000\\uE001\\uE003]*)\\uE001\\s*')
_rx32 = _re_hoist.compile('\\s*[\\uE000\\uE003](?P<f>[^\\uE000\\uE001\\uE003]*)\\uE001\\s*(?P<n>\\(\\s*[\\w.\\-\\u2013,]{1,10}\\s*\\))\\s*')
_rx33 = _re_hoist.compile('\\s*(?P<n>\\(\\s*[\\w.\\-\\u2013,]{1,10}\\s*\\))\\s*[\\uE000\\uE003](?P<f>[^\\uE000\\uE001\\uE003]*)\\uE001\\s*')
_rx34 = _re_hoist.compile('[\\uE000\\uE003]([^\\uE000\\uE001\\uE003]*)\\uE001')
_rx35 = _re_hoist.compile('\\n+')
_rx36 = _re_hoist.compile('[.!?:;,。]\\s*$')
_rx37 = _re_hoist.compile('^(https?:|mailto:|tel:|www\\.)')
_rx38 = _re_hoist.compile('^\\s*(\\d{1,3}[.)]|[가-하][.)]|\\(\\d{1,3}\\)|[a-z][.)]|[•○●◦■□▪\\-–—*·])\\s*')
_rx39 = _re_hoist.compile('^\\s*(\\d{1,3}[.)]|[가-하][.)]|\\(\\d{1,3}\\)|[a-z][.)])\\s+')
_rx40 = _re_hoist.compile('^[+\\-\\u2212\\u2013\\u25bc\\u25b2\\u25be\\u25b4\\u203a\\u00bb\\u2304]\\s+|\\s+[+\\-\\u2212\\u2013\\u25bc\\u25b2\\u25be\\u25b4\\u203a\\u00bb\\u2304]$')
_rx41 = _re_hoist.compile('h[1-6]')
_rx42 = _re_hoist.compile('mso-list:\\s*l\\d+\\s+level\\d+')
_rx43 = _re_hoist.compile('\\(\\s*[\\w.\\-\\u2013,]{1,10}\\s*\\)')
_rx44 = _re_hoist.compile('\\W+')
_rx45 = _re_hoist.compile('mso-list:\\s*l(\\d+)\\s+level(\\d+)')
_rx46 = _re_hoist.compile('mso-list:\\s*Ignore', 2)
_rx47 = _re_hoist.compile('^([\\u00b7\\u2022\\u25aa\\u25cf\\u25cb\\u25a0\\u2013o\\-\\*]|\\(?\\d{1,3}[.)]|[a-zA-Z][.)]|[ivxIVX]+[.)])\\s+(?=\\S)')
_rx48 = _re_hoist.compile('\\(?[0-9a-zA-Z]{1,4}[.)]')
_rx49 = _re_hoist.compile('(^|[\\s_-])mobile($|[\\s_-])', 2)
_rx50 = _re_hoist.compile('\\||\\n')
_rx51 = _re_hoist.compile('(^|[\\s_-])(content|contents|article|main|body|view|post|entry|text|story|cont|detail|read)($|[\\s_-]|\\d)', 2)
_rx52 = _re_hoist.compile('(^|[\\s_-])(nav|navi|menu|gnb|lnb|snb|footer|foot|header|head|sidebar|side|aside|banner|breadcrumb|util|share|sns|social|related|comments?|ad|ads|advert|popup|modal|skip|search|login|quick|top|cookie|feedback|survey|tag|tags|rank|ranking|popular|recommend|widget)($|[\\s_-]|\\d)', 2)
_rx53 = _re_hoist.compile('(^|[-_])(no|without|has|with|hide|hidden|show|is|not|disable|disabled|remove)[-_]$', 2)
_rx54 = _re_hoist.compile('(^|[-_])(padding|margin|gutter|spacing|space|align|border|color|bg|size|width|height|font|table|cell|row|col|column|grid|flex|mobile|desktop|zebra|bl|with|no|has|is|inline|block)([-_]|$|\\d)', 2)
_rx55 = _re_hoist.compile('[a-z0-9]+[-_]$', 2)
_rx56 = _re_hoist.compile('(^|[-_])(back|go|goto|page|scroll|to|btn|button|move|quick|site|float|floating|fixed|sticky|nav|navi|menu|gnb|lnb|header|head|bar|ad|ads|banner|util|utility|login|search|layer|popup|modal)[-_]$', 2)
_rx57 = _re_hoist.compile('(card|panel)[-_]footer', 2)
_rx58 = _re_hoist.compile('^(nav|navi|menu|gnb|lnb|snb|footer|foot|sidebar|aside|banner|breadcrumb|util|share|sns|social|related|comment|cookie|feedback|widget)\\d*$', 2)
_rx59 = _re_hoist.compile('(^|[_-])metadata$', 2)
_rx60 = _re_hoist.compile('[\\s_-]+')
_rx61 = _re_hoist.compile('\\S\\.(?:pdf|hwpx?|docx?|xlsx?|pptx?|odt|ods|odp|hwt|zip|txt|csv|rtf)$', 2)
_rx62 = _re_hoist.compile('(^|[\\s_-])(logo|brand|site-?title|site-?name|sitename|navbar-brand|masthead-title)($|[\\s_-])', 2)
_rx63 = _re_hoist.compile('(^|[\\s_-])(location|crumbs?|path|trail|history|sitemap)($|[\\s_-])', 2)
_rx64 = _re_hoist.compile('\\s[>\\u203a\\u00bb|/]\\s')
_rx65 = _re_hoist.compile('copyright|\\u00a9|\\u24d2|all\\s+rights\\s+reserved|\\ubaa8\\ub4e0\\s*\\uad8c\\ub9ac|\\uc800\\uc791\\uad8c', 2)
_rx66 = _re_hoist.compile('[A-Za-z][A-Za-z0-9+.-]*:|//')
_rx67 = _re_hoist.compile('(?:^|[^a-z0-9])(?:nav|navi|navbar|navigation|menu|gnb|lnb|snb|sitemap|breadcrumbs?|toolbar|topbar)(?:[^a-z0-9]|$)', 2)
_rx68 = _re_hoist.compile('^\\s*(?:\\d{1,3}\\s*[.)]|[(\\[]\\s*\\d{1,3}\\s*[)\\]]|[\\uac00-\\ud7a3A-Za-z]\\s*[.)]|[IVXivx]{1,5}\\s*[.)])')
_rx69 = _re_hoist.compile('[>\\u203a\\u00bb\\u2192\\u2023\\u25b6\\u276f/|\\\\\\u00b7]|&gt;')
_rx70 = _re_hoist.compile('(?<![\\w.])(?!void\\b|return\\b)[\\w.$]+\\s*\\([^)]*[\'\\"\\d]')
_rx71 = _re_hoist.compile('(^|[\\s_-])((visible|hidden|show|hide)[-_](xs|sm|md|lg|xl|phone|tablet|mobile|desktop|pc)|(mobile|mob|mo|pc|desktop|tablet)[-_](only|view|show|hide|ver|version)|(only|view)[-_](mobile|mo|pc|desktop)|d-(sm-|md-|lg-|xl-)?none)($|[\\s_-])', 2)
_rx72 = _re_hoist.compile('(^|[\\s_-])(pagination|pager|paging|paginate|page-?numbers|pagenavi|page-?nav|page_?links?)($|[\\s_-])', 2)
_rx73 = _re_hoist.compile('@media[^{]*\\{(?:[^{}]*\\{[^{}]*\\})*[^{}]*\\}')
_rx74 = _re_hoist.compile('@(?:font-face|keyframes|-webkit-keyframes|page)[^{]*\\{(?:[^{}]*\\{[^{}]*\\})*[^{}]*\\}')
_rx75 = _re_hoist.compile('^\\s*<\\?xml[^>]*\\?>')
_rx76 = _re_hoist.compile('\\d')
_rx77 = _re_hoist.compile('\\s*[(\\[（][^()\\[\\]（）]{1,40}[)\\]）]\\s*')
_rx78 = _re_hoist.compile('\\s+[|\\u2502\\uff5c\\u00bb>\\u2013\\u2014\\u2212-]\\s+|\\s*[|\\uff5c\\u00bb]\\s*')
_rx79 = _re_hoist.compile('<h1[\\s>/]', 2)
_rx80 = _re_hoist.compile('\\s+[|\\u2502\\uff5c\\u00bb>\\u2013\\u2014\\u2212:-]\\s+|\\s*[|\\uff5c\\u00bb]\\s*|\\s*:\\s+')
_rx81 = _re_hoist.compile('[\\W_]+')
_rx82 = _re_hoist.compile('[\\uac00-\\ud7a3]')
_rx83 = _re_hoist.compile('(untitled|index|document|\\W*)', 2)
_rx84 = _re_hoist.compile('(home|untitled|index|document|\\W*)', 2)
_rx85 = _re_hoist.compile('[A-Za-z0-9\\uac00-\\ud7a3]')
_rx86 = _re_hoist.compile('[\\u00c0-\\u00ff\\u0080-\\u009f]{2}')
_rx87 = _re_hoist.compile('(?s)<!--.*?-->|<script.*?</script>')

DROP = {"script", "style", "noscript", "template", "svg", "canvas", "iframe", "object", "embed", "button", "select",
        "input", "textarea", "option", "head", "title", "meta", "link"}
CHROME = {"nav": "header", "header": "header", "footer": "footer", "aside": "footer"}
BLOCK = {"p", "div", "section", "article", "main", "body", "center", "address", "details", "summary", "fieldset",
         "form", "blockquote", "dl", "dd", "dt", "hgroup", "html"}
OLTYPE = {"1": "DIGIT", "a": "LATIN_SMALL", "A": "LATIN_CAPITAL", "i": "ROMAN_SMALL", "I": "ROMAN_CAPITAL"}


def _hconv_enc():
    return _hc("encfix")


def _hconv_cp1252():
    return _hc("enccp1252")


_CS_ALIAS = {"iso-8859-1": "cp1252", "iso8859-1": "cp1252", "latin1": "cp1252", "latin-1": "cp1252", "l1": "cp1252",
             "us-ascii": "cp1252", "ascii": "cp1252", "ansi_x3.4-1968": "cp1252", "windows-1252": "cp1252",
             "ks_c_5601-1987": "cp949", "ks_c_5601": "cp949", "ksc5601": "cp949", "ksc_5601": "cp949", "ks_c_5601-1989": "cp949",
             "euc-kr": "cp949", "euckr": "cp949", "x-euc-kr": "cp949", "korean": "cp949", "x-windows-949": "cp949",
             "windows-949": "cp949", "uhc": "cp949", "gb2312": "gb18030", "gbk": "gb18030", "big5": "big5hkscs",
             "shift_jis": "cp932", "shift-jis": "cp932", "sjis": "cp932", "x-sjis": "cp932", "iso-8859-9": "cp1254"}


def _utf16_nobom(data):
    s = data[:8192]
    if len(s) < 8:
        return None
    ev, od = s[0::2].count(0), s[1::2].count(0)
    if od >= 4 and ev * 10 <= od:
        return "utf-16-le"
    if ev >= 4 and od * 10 <= ev:
        return "utf-16-be"
    return None


def _hangul_ok(t):
    h = sum("\uac00" <= c <= "\ud7a3" for c in t)
    o = sum(c > "\x7f" and c.isalpha() and not ("\uac00" <= c <= "\ud7a3") for c in t)
    if h < o:
        return False
    if h == 0:
        return True
    h2 = sum(len(r) for r in _rx1.findall(t))
    return h2 >= 0.6 * h


def japanese(data, cut=0):
    if not _hc("encsjis"):
        return None
    for k in range(cut + 1):
        try:
            t = data[:len(data) - k].decode("cp932")
            break
        except UnicodeDecodeError:
            continue
    else:
        return None
    hi = [c for c in t if c > "\x7f"]
    if sum("\u3041" <= c <= "\u30fe" for c in hi) < max(2, 0.12 * len(hi)) and not re.search("[\u4e00-\u9fff]{4}", t) or sum("\uff61" <= c <= "\uff9f" for c in hi) > 0.2 * len(hi):
        return None
    h = [c for c in data.decode("cp949", "ignore") if "\uac00" <= c <= "\ud7a3"]
    return t if sum(1 for c in h if len(c.encode("euc-kr", "ignore")) != 2) > 0.1 * len(h) or len(h) < 0.3 * len(hi) else None


def _compared(data, cs):
    from .. import textenc
    cs = {"euc-jp": "euc_jp", "latin-1": "cp1252"}.get(cs, cs)
    got = textenc.read(data, cs or None) if not cs or cs in textenc.READINGS else None
    if got and got[1] == "cp1252" and not _hconv_cp1252():
        old = data.rstrip(b"\x00\x1a").decode("latin-1")
        return old if len(old) == len(got[0]) else got[0]
    return got and got[0]


def decode(data, hint=None):
    if not _hconv_enc():
        return _decode_old(data)
    if data.startswith(b"\xef\xbb\xbf"):
        return data[3:].decode("utf-8", "replace")
    if data.startswith((b"\xff\xfe\x00\x00", b"\x00\x00\xfe\xff")):
        return data.decode("utf-32", "replace")
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16", "replace")
    compare = _hc("enccompare")
    u16 = _utf16_nobom(data)
    if u16 and not compare:
        return data.decode(u16, "replace").lstrip("\ufeff")
    cs = hint
    if not cs:
        m = re.search(rb'charset\s*=\s*["\']?([A-Za-z0-9_\-]+)', data[:4096]) or \
            re.match(rb'\s*<\?xml[^>]*?encoding\s*=\s*["\']([A-Za-z0-9_\-]+)', data)
        cs = m.group(1).decode("ascii") if m else None
    cs = (cs or "").strip().lower()
    if cs in ("utf-8", "utf8", "unicode-1-1-utf-8", "x-unicode20utf8"):
        cs = "utf-8"
    elif cs.startswith(("utf-16", "utf-32", "ucs-2", "unicode", "utf16", "utf32")):
        cs = "utf-8"
    cs = _CS_ALIAS.get(cs, cs)
    if cs == "cp1252" and not _hconv_cp1252():
        cs = "latin-1"
    if cs:
        try:
            "".encode(cs)
        except LookupError:
            cs = ""
    if compare:
        t = _compared(data, cs)
        if t is not None:
            return t
        if u16:
            return data.decode(u16, "replace").lstrip("\ufeff")
    try:
        return data.decode("utf-8")
    except UnicodeDecodeError:
        pass
    if cs and cs != "utf-8":
        try:
            t = data.decode(cs)
            if cs != "cp949" or _hangul_ok(t):
                return t
        except UnicodeDecodeError:
            pass
    if not cs:
        t = japanese(data)
        if t is not None:
            return t
    try:
        t = data.decode("cp949")
        if _hangul_ok(t):
            return t
    except UnicodeDecodeError:
        pass
    if cs in ("cp1252", "latin-1"):
        return data.decode("latin-1")
    if cs:
        return data.decode(cs, "replace")
    if _hconv_cp1252():
        try:
            return data.decode("cp1252")
        except UnicodeDecodeError:
            pass
    return data.decode("latin-1")


def _decode_old(data):
    if data.startswith(b"\xef\xbb\xbf"):
        return data[3:].decode("utf-8", "replace")
    if data.startswith((b"\xff\xfe", b"\xfe\xff")):
        return data.decode("utf-16", "replace")
    m = re.search(rb'charset=["\']?([A-Za-z0-9_\-]+)', data[:4096])
    if m:
        try:
            return data.decode(m.group(1).decode("ascii").replace("ks_c_5601-1987", "cp949"), "replace")
        except LookupError:
            pass
    for enc in ("utf-8", "cp949"):
        try:
            return data.decode(enc)
        except UnicodeDecodeError:
            continue
    return data.decode("latin-1")


HIDDEN_CLS = _rx2


HIDDEN_PRE = _rx3
HIDPRE_DEFAULT = False


A11Y_CLS = _rx4


SR_ONLY = _rx5


def _hidpre():
    import os
    env = os.environ.get("ATPARSER_HCONV", "")
    return ("+html_hidpre" in env) or (HIDPRE_DEFAULT and "-html_hidpre" not in env)


def _wsnorm(s):
    s = _rx6.sub(" ", s)
    return _rx7.sub("\n", s)


OVERLAY_CLS = _rx8


def _overlay(el):
    if el.tag in ("dialog",):
        return el.get("open") is None
    if (el.get("role") or "").lower() in ("dialog", "alertdialog") or (el.get("aria-modal") or "").lower() == "true":
        return True
    return bool(OVERLAY_CLS.search(el.get("class") or "")) or (el.get("id") or "").lower() in ("cookie-law-info-bar", "cookie-notice", "cookiebanner", "cookie-banner", "onetrust-consent-sdk", "cmplz-cookiebanner")


def _ir_content(el):
    if any(isinstance(d.tag, str) and d.tag.lower() in ("h1", "h2", "h3", "h4", "h5", "h6", "p", "ul", "ol", "table", "dl") for d in el.iterdescendants()):
        return True
    return len(" ".join(el.itertext()).split()) >= 10 and len("".join(el.itertext()).strip()) >= 60


_HID_DECL = _re_hoist.compile(r"(?<![-\w])(display|visibility)\s*:\s*([a-z-]+)", 2)
_HID_SEL = _re_hoist.compile(r"^([a-z][a-z0-9]*)?(?:([.#])([\w-]+))?$", 2)


def parse_hidden(text):
    out, shown = {}, set()
    for sel, body in _CSS_RULE.findall(_CSS_COMMENT.sub("", text or "")):
        v = None
        for m in _HID_DECL.finditer(body):
            k, val = m.group(1).lower(), m.group(2).lower()
            if k == "display":
                v = (val == "none")
            elif val in ("hidden", "collapse"):
                v = True
            elif v is None:
                v = False
        if v is None:
            continue
        for one in sel.split(","):
            one = one.strip().lower()
            mm = _HID_SEL.match(one)
            if mm and one:
                out[one] = v
            if not v and not mm and _re_hoist.search(r":(?:hover|focus|focus-within|active|target)\b", one):
                continue
            if not v or not mm:
                shown.update(x[1:] for x in _re_hoist.findall(r"[.#][\w-]+", one))
    out[""] = shown
    return out


def _css_hidden(el):
    h = _STATE.get("hidsel")
    if not h:
        return False
    tag = el.tag.lower() if isinstance(el.tag, str) else ""
    got = None
    tog = h.get("") or ()
    if any(c in tog for c in (el.get("class") or "").lower().split()) or (el.get("id") or "").lower() in tog:
        return False
    for k in ([tag] if tag in h else []):
        got = h[k]
    for c in (el.get("class") or "").lower().split():
        for k in ("." + c, tag + "." + c):
            if k in h:
                got = h[k]
    i = (el.get("id") or "").lower()
    if i:
        for k in ("#" + i, tag + "#" + i):
            if k in h:
                got = h[k]
    return bool(got)


_MENUISH = _re_hoist.compile(r"(^|[\s_-])(nav|navi|navbar|navigation|menu|gnb|lnb|snb|sitemap|search|login|modal|popup|pop|layer|dialog|dropdown|drawer|offcanvas|sidebar|cart|lang|language|share|sns|cookie|toast|tooltip)($|[\s_-]|\d)", 2)


def _toggled_panels(root):
    out = set()
    ctl = [c for c in root.xpath(".//*[@aria-controls or @data-bs-target or @data-target or @data-bs-toggle or @data-toggle or @role]")
           if c.tag in ("button", "a", "summary", "div", "span", "li", "h2", "h3", "h4", "h5", "dt")]
    ids = {}
    if ctl:
        for x in root.xpath(".//*[@id]"):
            if isinstance(x.tag, str) and x.get("id"):
                ids.setdefault(x.get("id"), x)
        if root.get("id"):
            ids[root.get("id")] = root
    for c in ctl:
        role = (c.get("role") or "").lower()
        t = c.get("aria-controls") or c.get("data-bs-target") or c.get("data-target") or ((c.get("href") or "") if role == "tab" or (c.get("data-bs-toggle") or c.get("data-toggle") or "").lower() in ("tab", "pill", "collapse") else "")
        if not t or c.tag not in ("button", "a", "summary") and role not in ("button", "tab"):
            continue
        lab = "".join(c.itertext()).strip()
        if sum(ch.isalnum() for ch in lab) < 2:
            continue
        for one in t.split():
            el = ids.get(one.lstrip("#"))
            if el is not None and el is not c:
                out.add(el)
    for x in root.xpath(".//*[@role and @aria-labelledby]"):
        if x.tag in ("div", "section", "article", "dd", "li") and (x.get("role") or "").lower() == "tabpanel" and x.get("aria-labelledby"):
            out.add(x)
    ok = set()
    for el in out:
        if any(isinstance(a.tag, str) and (a.tag.lower() in ("nav", "header", "footer", "form") and not (a.tag.lower() == "header" and any(b.tag == "article" for b in a.iterancestors())) or
                                           _MENUISH.search((a.get("class") or "") + " " + _idword(a))) for a in [el] + list(el.iterancestors())):
            continue
        if (el.get("role") or "").lower() in ("menu", "menubar", "listbox", "dialog", "alertdialog", "navigation", "search", "tooltip") or (el.get("aria-modal") or "").lower() == "true":
            continue
        t, lk = _node_text_len(el)
        if t >= 8 and lk <= 0.5 * t and not any(True for _ in el.iter("nav", "form")):
            ok.add(el)
    return ok


def _hidden(el):
    if el in _STATE.get("panels", ()):
        return False
    if _STATE.get("epub") and "pagebreak" in _sem(el) and _hc("epubpb"):
        return True
    if _STATE["soft"]:
        if _STATE.get("softfoot") and A11Y_CLS.search(el.get("class") or ""):
            return True
    elif HIDDEN_CLS.search(el.get("class") or ""):
        if _on() and _hc("htmlir") and _rx9.search(el.get("class") or "") and not _rx10.search(el.get("class") or "") and _ir_content(el):
            pass
        else:
            return True
    elif _hidpre() and HIDDEN_PRE.search(el.get("class") or ""):
        return True
    if _on() and SR_ONLY.search(el.get("class") or ""):
        return True
    if _on() and hconv_html("modal") and _overlay(el):
        return True
    st = (el.get("style") or "").replace(" ", "").lower()
    if _wh("hidcss") and (("visibility:hidden" in st or "visibility:collapse" in st) or (not st.count("display:") and _css_hidden(el))):
        return True
    return el.get("hidden") is not None or "display:none" in st or el.get("aria-hidden") == "true" and el.tag in ("span", "div")


def _sem(el):
    a, b, c = el.get("epub:type"), el.get("{http://www.idpf.org/2007/ops}type"), el.get("role")
    if not (a or b or c):
        return set()
    if c and _on() and hconv_html("rolenote"):
        c = " ".join(x for x in c.split() if x.lower().startswith("doc-"))
    v = " ".join((a or "", b or "", c or ""))
    return {x[4:] if x.startswith("doc-") else x for x in v.lower().split()}


NOTE_BODY = {"footnote", "endnote", "rearnote", "note"}
NOTE_LIST = {"footnotes", "endnotes", "rearnotes"}


_CSS_COMMENT = _rx11
_CSS_RULE = _rx12
_CSS_SIZE = _rx13
_CSS_SIZE_KW = _rx14
_CSS_LEN = _rx15
_CSS_INDENT = _rx16
_CSS_MLEFT = _rx17
_CSS_MARGIN = _rx18
_CSS_WEIGHT = _rx19
_CSS_CACHE = {}


def _parse_css(text, base=12.0):
    key = (text, base)
    r = _CSS_CACHE.get(key)
    if r is None:
        r = _parse_css0(text, base)
        if len(_CSS_CACHE) > 4096:
            _CSS_CACHE.clear()
        _CSS_CACHE[key] = r
    return r


def parse_css(text, base=12.0):
    return {k: dict(v) for k, v in _parse_css(text, base).items()}


def _inline_css(style):
    return _parse_css("x{%s}" % style).get("x", {})


def _parse_css0(text, base=12.0):
    out = {}
    for sel, body in _CSS_RULE.findall(_CSS_COMMENT.sub("", text or "")):
        d = {}
        m = _CSS_SIZE.search(body)
        if m:
            v, u = float(m.group(1)), m.group(2) or "px"
            d["size"] = {"pt": v, "px": v * 0.75, "em": v * base, "rem": v * base, "%": v * base / 100}[u]
        else:
            m = _CSS_SIZE_KW.search(body)
            if m:
                d["size"] = base * {"xx-large": 2.0, "x-large": 1.5, "large": 1.2, "larger": 1.2, "medium": 1.0,
                                    "small": 0.85, "x-small": 0.7}[m.group(1)]
        def _len(x):
            mm = _CSS_LEN.match(x.strip())
            if not mm:
                return None
            v, u = float(mm.group(1)), mm.group(2) or "px"
            return v * {"in": 72, "pt": 1, "px": 0.75, "em": base, "rem": base, "cm": 28.35, "mm": 2.835}[u]
        m = _CSS_INDENT.search(body)
        if m and _len(m.group(1)) is not None:
            d["indent"] = _len(m.group(1))
        m = _CSS_MLEFT.search(body)
        if m and _len(m.group(1)) is not None:
            d["mleft"] = _len(m.group(1))
        else:
            m = _CSS_MARGIN.search(body)
            if m:
                parts = m.group(1).split()
                k = {1: 0, 2: 1, 3: 1, 4: 3}.get(len(parts))
                if k is not None and _len(parts[k]) is not None:
                    d["mleft"] = _len(parts[k])
        m = _CSS_WEIGHT.search(body)
        if m:
            d["bold"] = m.group(1) in ("bold", "bolder") or (m.group(1).isdigit() and int(m.group(1)) >= 600)
        if d:
            for one in sel.split(","):
                out[one.strip()] = dict(out.get(one.strip(), {}), **d)
    return out


def _in_cell(e):
    return any(isinstance(a.tag, str) and a.tag.lower() in ("td", "th") for a in e.iterancestors())


_IND_UNIT = {"in": 72.0, "pt": 1.0, "px": 0.75, "em": 12.0, "rem": 12.0, "cm": 28.35, "mm": 2.835, "pc": 12.0, "ex": 6.0, "ch": 6.0, "%": 0.12,
             "vw": 0.12, "vh": 0.12, "q": 0.709}
_IND_LEN = _re_hoist.compile(r"^\s*(-?\d*\.?\d+)\s*([a-z%]*)\s*$", 2)
_IND_DECL = _re_hoist.compile(r"(?<![-\w])(margin-left|padding-left|margin-inline-start|padding-inline-start|margin|padding)\s*:\s*([^;}]+)", 2)


def _ind_len(x):
    m = _IND_LEN.match(x.replace("!important", ""))
    if not m:
        return None
    v, u = float(m.group(1)), m.group(2).lower()
    if not u:
        return 0.0 if v == 0 else v * 0.75
    return v * _IND_UNIT[u] if u in _IND_UNIT else None


def indent_of_decls(body):
    tot, seen = 0.0, False
    last = {}
    for m in _IND_DECL.finditer(body or ""):
        prop, val = m.group(1).lower(), m.group(2).strip()
        if prop in ("margin", "padding"):
            parts = val.replace("!important", "").split()
            k = {1: 0, 2: 1, 3: 1, 4: 3}.get(len(parts))
            if k is None:
                continue
            val = parts[k]
            prop = prop + "-left"
        elif prop.endswith("inline-start"):
            prop = prop.split("-")[0] + "-left"
        v = _ind_len(val)
        if v is not None:
            last[prop] = v
    if last:
        seen = True
        tot = sum(last.values())
    return tot if seen else None


def parse_indents(text):
    out = {}
    for sel, body in _CSS_RULE.findall(_CSS_COMMENT.sub("", text or "")):
        v = indent_of_decls(body)
        if v is None:
            continue
        for one in sel.split(","):
            one = one.strip()
            if one and " " not in one and ">" not in one and ":" not in one and "[" not in one:
                out[one] = v
    return out


IMG_NAME = _rx20


def _stacked_cells(tbl, cas):
    from .webctl import stacked_cells
    return stacked_cells(tbl, cas)


def _own_cells(tbl):
    out = []
    for tr in tbl.iter("tr"):
        p = tr.getparent()
        while p is not None and p.tag != "table":
            p = p.getparent()
        if p is tbl:
            out.extend(td for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th"))
    return out


_LABEL_SPAN = _rx21
_NUMCELL = _rx22


def _numbered_table(tbl):
    out = []
    for tr in tbl.iter("tr"):
        p = tr.getparent()
        while p is not None and p.tag != "table":
            p = p.getparent()
        if p is not tbl:
            continue
        cells = [td for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th")]
        txt = ["".join(td.itertext()).strip() for td in cells]
        if not any(txt):
            continue
        if len(cells) != 2 or cells[0].tag.lower() == "th" or cells[1].tag.lower() == "th":
            return None
        m = _NUMCELL.match(txt[0])
        if not m or not txt[1]:
            return None
        if cells[1].find(".//table") is not None or cells[1].find(".//ul") is not None or cells[1].find(".//ol") is not None:
            return None
        out.append((int(m.group(1)), cells[1]))
    if len(out) < (1 if (_STATE.get("epub") and _hc("epubnum1")) else 2) or any(b[0] <= a[0] for a, b in zip(out, out[1:])):
        return None
    return out


def _split_spacer_table(tbl):
    import copy as _cp
    from lxml import etree as _et
    trs = []
    for tr in tbl.iter("tr"):
        p = tr.getparent()
        while p is not None and p.tag != "table":
            p = p.getparent()
        if p is tbl:
            trs.append(tr)
    if len(trs) < 5:
        return [tbl]

    def cells(tr):
        return [td for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th")]

    def empty(tr):
        cs = cells(tr)
        return bool(cs) and all(not "".join(td.itertext()).replace("\xa0", "").replace("\u3000", "").strip() and td.find(".//img") is None
                                and td.find(".//table") is None for td in cs)

    def all_th(tr):
        cs = cells(tr)
        return len(cs) >= 2 and all(td.tag.lower() == "th" for td in cs)

    def reach(i):
        out = i
        for td in cells(trs[i]):
            try:
                out = max(out, i + int((td.get("rowspan") or "1").strip() or 1) - 1)
            except ValueError:
                return len(trs)
        return out
    cuts = [i for i in range(2, len(trs) - 1) if empty(trs[i]) and all_th(trs[i + 1]) and max(reach(j) for j in range(i + 1)) <= i]
    if not cuts:
        return [tbl]
    bounds = [0] + [c + 1 for c in cuts]
    ends = cuts + [len(trs)]
    out = []
    for k, (a, b) in enumerate(zip(bounds, ends)):
        part = trs[a:b]
        if len(part) < 2:
            return [tbl]
        nt = _et.Element("table")
        for kk, v in tbl.attrib.items():
            nt.set(kk, v)
        if k == 0:
            for ch in tbl:
                if isinstance(ch.tag, str) and ch.tag.lower() == "caption":
                    nt.append(_cp.deepcopy(ch))
        for tr in part:
            nt.append(_cp.deepcopy(tr))
        out.append(nt)
    return out


def _own_tbl(tr):
    p = tr.getparent()
    while p is not None and p.tag != "table":
        p = p.getparent()
    return p


def _mail_split(tbl, cas=None):
    from ..structure import hconv
    if not hconv(None, "mailsplit"):
        return False
    full = multi = 0
    first = None
    for tr in tbl.iter("tr"):
        if _own_tbl(tr) is not tbl:
            continue
        tds = [td for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th")]
        if not tds:
            continue
        cs = (tds[0].get("colspan") or "1")
        if first is None:
            first = len(tds) == 1 and cs.isdigit() and int(cs) >= 2
        if len(tds) == 1 and cs.isdigit() and int(cs) >= 2:
            full += 1
        elif len(tds) >= 2:
            multi += 1
    if first and full == 1 and multi >= 2 and _wh("mailtitle"):
        t = _rx23.sub(" ", "".join(next(c for c in _own_cells(tbl)).itertext())).strip()
        if len(t) <= 80 and not _rx36.search(t) and (_ruled(tbl, cas) or any(c.tag.lower() == "th" for c in _own_cells(tbl))):
            return False
    return bool(first) and full >= 1 and multi >= 2


def _ruled(tbl, cas=None):
    b = (tbl.get("border") or "").strip()
    if b.isdigit():
        return int(b) >= 1
    if cas is None:
        return False
    from .cssbox import has_rule
    if has_rule(cas.declared(tbl)):
        return True
    for td in _own_cells(tbl)[:6]:
        if has_rule(cas.declared(td)):
            return True
    return False


def _layout_table(tbl, cas=None):
    cells = _own_cells(tbl)
    if not cells:
        return True
    rows = {td.getparent() for td in cells}
    ncols = max(sum(max(1, int(td.get("colspan", "1") or 1) if str(td.get("colspan", "1") or "1").isdigit() else 1)
                    for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th"))
                for tr in tbl.iter("tr"))
    nested = sum(1 for td in cells if td.find(".//table") is not None)
    if nested and nested >= 0.34 * len(cells):
        return True
    def own_text(td):
        n = len(td.xpath("ancestor::table"))
        return "".join(td.xpath(".//text()[count(ancestor::table) = %d]" % n)).strip()
    full = [td for td in cells if own_text(td)]
    if len(cells) >= 3 and len(full) * 2 < len(cells) and (nested or any(td.find(".//img") is not None for td in cells)):
        return True
    if _wh("griddata") and ncols >= 2 and len(rows) >= 2 and (tbl.get("border") or "0").strip().isdigit() and int((tbl.get("border") or "0").strip()) >= 1:
        return False
    if _wh("ruledtab") and len(full) >= 2 and _ruled(tbl, cas):
        return False
    for td in cells:
        if td.find(".//ul") is not None or td.find(".//ol") is not None or td.find(".//hr") is not None or \
                any(td.find(".//h%d" % i) is not None for i in range(1, 7)):
            return True
    if len(rows) == 1 or ncols == 1:
        return True
    return False


_GLYPH_NUM = re.compile(r"^(?:\((\d{1,3}|[A-Za-z])\)|(\d{1,3})[.)]|([A-Za-z])[.)])(?=[\s\u00a0])")


class _Pic(str):
    def __new__(cls, el):
        s = str.__new__(cls, "\u25a1")
        s.el = el
        return s


class _Code(str):
    lang = ""


class Walker:
    def __init__(self, css=None, base=None, flat=False):
        self.flat = flat
        self.blocks = []
        self.chrome = []
        self.hidx = {}
        self.heads = []
        self.css = css or {}
        self.cssind = {}
        self.labels = None
        self.cas = None
        self.base = base

    def _own_style(self, e):
        s1 = {}
        for cls in (e.get("class") or "").split():
            s1.update(self.css.get("." + cls, {}))
            s1.update(self.css.get(e.tag + "." + cls, {}))
        s1.update(_inline_css(e.get("style") or ""))
        return s1

    def indent_of(self, e):
        v = indent_of_decls(e.get("style") or "")
        if v is not None:
            return v
        got = None
        for cls in (e.get("class") or "").split():
            for key in ("." + cls, e.tag.lower() + "." + cls):
                if key in self.cssind:
                    got = self.cssind[key]
        return got

    def style_of(self, el, run=None, tot=None):
        st = {}
        _ok = None
        _epan = getattr(self, "epub", False) and _hc("epubspan")
        if not _epan:
            _spans = []
            for _x in el.iter("span", "b", "strong"):
                _spans.append(_x)
                if len(_spans) == 3:
                    break
            _tot = len("".join(el.itertext()).strip()) or 1
        if _epan:
            if run is not None:
                _spans = []
                for rc in run:
                    if isinstance(rc.tag, str):
                        if rc.tag in ("span", "b", "strong"):
                            _spans.append(rc)
                        _spans.extend(x for x in rc.iter("span", "b", "strong") if x is not rc)
                _tot = tot or 1
            else:
                _spans = [x for x in el.iter("span", "b", "strong")]
                _tot = len(_rx23.sub("", "".join(el.itertext()))) or 1
            _spans = _spans[:24]
            _grp, _seen = {}, []
            for x in _spans:
                if any(a in _seen for a in x.iterancestors()):
                    continue
                _seen.append(x)
                _s1 = self._own_style(x)
                _n = len(_rx23.sub("", "".join(x.itertext())))
                for _a in ("size", "bold"):
                    if _s1.get(_a) is not None:
                        _grp[(_a, _s1[_a])] = _grp.get((_a, _s1[_a]), 0) + _n
            _ok = set()
            for _a in ("size", "bold"):
                _c = sorted(((n, k) for k, n in _grp.items() if k[0] == _a), key=lambda t: -t[0])
                if _c and _c[0][0] >= (0.5 if _a == "bold" else 0.25) * _tot:
                    _ok.add(_c[0][1])
        for e in [el] + _spans:
            if not isinstance(e.tag, str):
                continue
            if _ok is not None and e is not el:
                _s1 = self._own_style(e)
                for _a in ("size", "bold"):
                    if _s1.get(_a) is not None and (_a, _s1[_a]) in _ok:
                        st[_a] = _s1[_a]
                for _a in [k for k in _s1 if k not in ("size", "bold")]:
                    st[_a] = _s1[_a]
            else:
                for cls in (e.get("class") or "").split():
                    st.update(self.css.get("." + cls, {}))
                    st.update(self.css.get(e.tag + "." + cls, {}))
                st.update(_inline_css(e.get("style") or ""))
            if e.tag in ("b", "strong") and (len(_rx23.sub("", "".join(e.itertext()))) >= 0.8 * _tot if _ok is not None else
                                             len("".join(e.itertext()).strip()) >= 0.8 * len("".join(el.itertext()).strip() or "x")):
                st["bold"] = True
        return st

    def _mt(self):
        from ..structure import _RFMT
        return not self.flat and bool(_RFMT) and _RFMT[-1] in ("html", "htm", "xhtml", "epub") and _hc("mathtex")

    def _math_run(self, e, tex=None, disp=None):
        if tex is None:
            from ..mathtex import math_tex
            tex = math_tex(e)
            disp = (e.get("display") or "").lower() == "block"
        tex = (tex or "").replace("\uE000", "").replace("\uE001", "").replace("\uE003", "").strip()
        if not tex:
            return ""
        if getattr(self, "_msent", False):
            return ("\uE003" if disp else "\uE000") + tex + "\uE001"
        return "$" + tex + "$"

    def _math_table(self, tbl):
        trs = list(tbl.iter("tr"))
        if len(trs) != 1 or any(True for _ in tbl.iter("table") if _ is not tbl):
            return None
        full = [td for td in trs[0] if isinstance(td.tag, str) and td.tag.lower() in ("td", "th") and "".join(td.itertext()).strip()]
        maths = [(td, m) for td in full for m in [x for x in td.iter() if isinstance(x.tag, str) and x.tag.lower().split(":")[-1] == "math"][:1]]
        if len(maths) != 1:
            return None
        full = [maths[0][0]]
        m0 = maths[0][1]
        labs = []
        for td in trs[0]:
            if isinstance(td.tag, str) and td.tag.lower() in ("td", "th") and td is not full[0]:
                lt = _rx23.sub(" ", "".join(td.itertext())).strip()
                if lt and not _rx24.fullmatch(lt):
                    return None
                if lt:
                    labs.append(lt)
        self._mlabs = labs
        if _rx23.sub("", "".join(full[0].itertext())) != _rx23.sub("", "".join(m0.itertext())):
            return None
        from ..mathtex import math_tex
        tex = math_tex(m0)
        return tex or None

    def inline_text(self, el, links):
        parts = []
        if _on() and el.tag == "a" and "noteref" in _sem(el) and hconv_html("rolenote"):
            return "[^%s]" % self.note_label(el)
        if isinstance(el.tag, str) and el.tag.lower().split(":")[-1] == "math" and self._mt():
            _mr = self._math_run(el)
            if _mr:
                return _mr
        if getattr(self, "epub", False) and isinstance(el.tag, str) and el.tag.lower() == "math":
            tex = el.get("alttext") or "".join(x.text or "" for x in el.iter() if isinstance(x.tag, str) and x.tag.endswith("annotation"))
            if tex.strip():
                return "$%s$" % tex.strip()

        keepbtn = _on() and hconv_html("btntext") and isinstance(el.tag, str) and el.tag.lower() in ("h1", "h2", "h3", "h4", "h5", "h6", "dt", "summary")
        inbtn = [0]

        def rec(e):
            if not isinstance(e.tag, str):
                if e.tail:
                    parts.append(e.tail)
                return
            t = e.tag.lower()
            if t == "input" and (e.get("type") or "").lower() == "checkbox" and not _hidden(e) and not self.flat and hconv_html("checkbox") and not _in_cell(e):
                parts.append("[x] " if e.get("checked") is not None and (e.get("checked") or "").lower() != "false" else "[ ] ")
                if e.tail:
                    parts.append(e.tail)
                return
            if (t in DROP and not (t == "button" and keepbtn) and not (t == "script" and self._mt() and (e.get("type") or "").lower().startswith("math/tex"))) or _hidden(e) or \
                    (inbtn[0] and not any(ch.isalnum() for ch in "".join(e.itertext()))):
                if e.tail:
                    parts.append(e.tail)
                return
            if t == "br":
                parts.append(BRMARK if getattr(self, "_brm", False) else "\n")
            elif t.split(":")[-1] == "math" and self._mt() and self._math_run(e):
                parts.append(" " + self._math_run(e) + " ")
            elif t == "script" and self._mt() and (e.get("type") or "").lower().startswith("math/tex") and "".join(e.itertext()).strip():
                _tx = "".join(e.itertext()).strip()
                parts.append(" " + self._math_run(e, _tx, "mode=display" in (e.get("type") or "")) + " ")
            elif t == "math":
                tex = e.get("alttext") or "".join(x.text or "" for x in e.iter() if isinstance(x.tag, str) and x.tag.endswith("annotation"))
                parts.append(" $%s$ " % tex.strip() if tex.strip() else " ".join(e.itertext()))
            elif t == "img":
                pass
            elif t == "a" and "noteref" in _sem(e):
                parts.append("[^%s]" % self.note_label(e))
            else:
                start = len("".join(parts))
                if t == "button":
                    inbtn[0] += 1
                if e.text:
                    parts.append(e.text)
                for c in e:
                    rec(c)
                if t == "button":
                    inbtn[0] -= 1
                if t == "span" and getattr(self, "epub", False) and _hc("epublabel") and (e.tail or "")[:1].strip() and \
                        _LABEL_SPAN.match("".join(e.itertext()).strip()) and not "".join(e.itertext())[-1:].isspace():
                    parts.append(" ")
                href = (e.get("href") or "").strip()
                if t == "a" and href and not href.startswith(("#", "javascript:")):
                    if not href.startswith(("http", "mailto", "tel:")) and self.base and not _hc("keeprel"):
                        from urllib.parse import urljoin
                        href = urljoin(self.base, href)
                    lt = "".join(parts)[start:].strip()
                    if _hc("linksp"):
                        lt = _wsnorm(lt)
                    if _on() and _hc("htmlmail0") and _rx25.fullmatch(href):
                        lt = ""
                    if lt and (href.startswith(("http", "mailto")) or (_hc("keeprel") and (self.base or (_on() and _hc("relnobase") and _rootrel(href))) and _relhref(href))):
                        links.append((lt, href))
            if e.tail:
                parts.append(e.tail)
        if el.text:
            parts.append(el.text)
        for c in el:
            rec(c)
        if _hc("alink") and isinstance(el.tag, str) and el.tag.lower() == "a" and "noteref" not in _sem(el):
            href = (el.get("href") or "").strip()
            if href and not href.startswith(("#", "javascript:")):
                if not href.startswith(("http", "mailto", "tel:")) and self.base and not _hc("keeprel"):
                    from urllib.parse import urljoin
                    href = urljoin(self.base, href)
                lt = "".join(parts).strip()
                if _hc("linksp"):
                    lt = _wsnorm(lt)
                if _on() and _hc("htmlmail0") and _rx25.fullmatch(href):
                    lt = ""
                if lt and (href.startswith(("http", "mailto")) or (_hc("keeprel") and (self.base or (_on() and _hc("relnobase") and _rootrel(href))) and _relhref(href))):
                    links.append((lt, href))
        s = "".join(parts)
        s = _rx26.sub(" ", s)
        s = _rx7.sub("\n", s)
        return s.strip()

    def note_label(self, a):
        lab = _rx27.sub("", "".join(a.itertext())) or str(len(getattr(self, "_notes", {})) + 1)
        href = (a.get("href") or "").split("#")[-1]
        if href:
            self.__dict__.setdefault("_notes", {})[href] = lab
        return lab

    def notes(self, el):
        if not (_sem(el) & NOTE_BODY):
            kids = [c for c in el.iter() if isinstance(c.tag, str) and c is not el and (_sem(c) & NOTE_BODY)]
            kids = kids or [c for c in el.iter("li")]
            for c in kids:
                self.notes_one(c)
            return
        self.notes_one(el)

    def notes_one(self, el):
        lk = []
        txt = _rx23.sub(" ", self.inline_text(el, lk)).strip()
        lab = getattr(self, "_notes", {}).get(el.get("id") or "")
        m = _rx28.match(txt)
        if lab is None and _on() and hconv_html("rolenote"):
            m = m if m and (m.group(1).isdigit() or not m.group(0).strip()[-1].isalnum()) else None
            if m is None and el.tag == "li" and el.getparent() is not None and el.getparent().tag == "ol":
                lab = str([x for x in el.getparent() if x.tag == "li"].index(el) + 1)
        if m and (lab is None or m.group(1) == lab):
            lab, txt = m.group(1), txt[m.end():]
        if txt:
            self.para("[^%s]: %s" % (lab or str(len(getattr(self, "_notes", {})) or 1), txt), lk, role="footnote")

    BRBUL = _rx29

    def _brlist(self, txt, raw=None):
        lines = [x.strip() for x in re.split(r"\s*%s\s*" % BRMARK, txt)]
        lines = [x for x in lines if x]
        if _on() and lines and self.BRBUL.match(lines[0]) and hconv_html("brhang"):
            lines = []
            for x in (raw or txt).split(BRMARK):
                y = " ".join(x.split())
                if lines and y and not self.BRBUL.match(y) and re.match(r"\s*\u00a0\s*\u00a0|\s*\u3000", x):
                    lines[-1] += " " + y
                elif y:
                    lines.append(y)
        if len(lines) < 2 or not all(self.BRBUL.match(x) for x in lines):
            return False
        for x in lines:
            self.blocks.append({"t": "p", "text": self.BRBUL.sub("", x), "role": "paragraph", "style": {}, "links": None,
                                "list": {"level": 0, "ordered": False, "marker": "\u2022", "explicit": True}})
        return True

    MBUL = _rx30

    def _bullet_runs(self, lines):
        lines = [x.strip() for x in lines if x.strip()]
        runs, k = set(), 0
        if getattr(self, "_bqd", 0):
            return runs
        while k < len(lines):
            if self.MBUL.match(lines[k]):
                e = k
                while e < len(lines) and self.MBUL.match(lines[e]):
                    e += 1
                if e - k >= 2:
                    runs.update(range(k, e))
                k = e
            else:
                k += 1
        return runs

    def _brlist_mail(self, txt, links):
        lines = [x.strip() for x in re.split(r"\s*%s\s*" % BRMARK, txt)]
        lines = [x for x in lines if x]
        runs = self._bullet_runs(lines)
        if not runs:
            return False
        groups = []
        for k, x in enumerate(lines):
            if k in runs:
                groups.append([True, self.MBUL.sub("", x)])
            elif groups and not groups[-1][0]:
                groups[-1][1] += " " + x
            else:
                groups.append([False, x])
        left = list(links)
        out = []
        for it, x in groups:
            mine = []
            for l in list(left):
                if l[0] and l[0] in x:
                    mine.append(l)
                    left.remove(l)
            out.append((it, x, mine))
        if left:
            return False
        for it, x, mine in out:
            if it:
                self.blocks.append({"t": "p", "text": x, "role": "paragraph", "style": {}, "links": mine or None,
                                    "list": {"level": 0, "ordered": False, "marker": "\u2022", "explicit": True}})
            else:
                self.para(x, mine)
        return True

    def para(self, text, links, role="paragraph", **kw):
        t = _clean(text)
        if t:
            b = {"t": "p", "text": t, "role": role, "style": {}, "links": links or None}
            if role == "paragraph" and getattr(self, "_bqn", 0) and _wh("bq"):
                b["quoted"] = self._bqn
            b.update(kw)
            self.blocks.append(b)

    def walk(self, el, list_level=0):
        top = not getattr(self, "_inwalk", False)
        self._inwalk = True
        try:
            self._walk(el, list_level)
        finally:
            if top:
                self._inwalk = False
                if self.cas is not None:
                    self.rank_runs()

    def _vl_mark(self, blk, el, nest):
        cas = self.cas
        if cas is None or not isinstance(el.tag, str):
            return
        tgt = el
        while True:
            if (tgt.text or "").strip():
                break
            nxt = next((c for c in tgt if isinstance(c.tag, str)), None)
            if nxt is None or nxt.tag.lower() not in ("p", "div", "section", "article", "blockquote", "span", "font", "b", "strong", "i", "em", "a") \
                    or any((c.tail or "").strip() for c in tgt if c is nxt):
                break
            tgt = nxt
        blk["_vl"] = (cas.left_of(tgt), nest)
        if getattr(self, "_bqn", 0) and _wh("bq"):
            blk["quoted"] = self._bqn

    def rank_runs(self):
        bl = self.blocks
        n = len(bl)
        if _on() and hconv_html("letterrun"):
            from .webctl import letter_runs
            letter_runs(bl)
        for i, b in enumerate(bl):
            gc = b.get("_gc")
            if gc is None:
                continue
            nb = [bl[j] for j in (i - 1, i + 1) if 0 <= j < n]
            if gc["sure"] or any(x.get("_gc") is not None or x.get("_vl") is not None for x in nb):
                b["_gcok"] = True
        for b in bl:
            if b.get("_gcok"):
                gc = b.pop("_gc")
                b["text"] = gc["text"]
                b["list"] = {"level": 0, "ordered": gc["ordered"], "marker": gc["marker"], "explicit": True}
                b["_vl"] = gc["vl"]
            else:
                b.pop("_gc", None)
            b.pop("_gcok", None)
        i = 0
        while i < n:
            if bl[i].get("_vl") is None:
                i += 1
                continue
            j, run = i, []
            while j < n:
                b = bl[j]
                if b.get("_vl") is not None:
                    run.append(b)
                elif b["t"] == "p":
                    break
                j += 1
            if run:
                from .cssbox import rank_levels
                for b, r in zip(run, rank_levels([b["_vl"] for b in run])):
                    b["list"]["level"] = r
                    del b["_vl"]
            i = j

    def _glyph_item(self, el, blk):
        t = blk.get("text") or ""
        if len(t) < 3 or getattr(self, "in_cell", False):
            return
        from .cssbox import lead_width, is_symbol
        m = _GLYPH_NUM.match(t)
        c0 = t[0]
        if not m and not (t[1] in " \u00a0\u3000\t" and (c0 == "o" or is_symbol(c0))):
            return
        cas = self.cas
        sure = cas.hanging(el) or lead_width(el, cas.font_size(el)) > 0
        ordered = False
        if m:
            ordered = True
            num = m.group(1) or m.group(2) or m.group(3)
            if num.isalpha():
                num = str(ord(num.lower()) - 96)
            rest = t[m.end():].strip()
            text, marker = num + ". " + rest, num + "."
        else:
            if c0 == "o" and not sure:
                return
            rest, marker = t[1:].strip(), "\u2022"
            text = rest
        if not rest:
            return
        blk["_gc"] = {"sure": bool(sure), "text": text, "ordered": ordered, "marker": marker,
                      "vl": (cas.left_of(el), 0)}
        if m and (m.group(1) or m.group(2) or m.group(3)).isalpha():
            blk["_gc"]["letter"] = int(num)

    def _walk(self, el, list_level=0):
        buf, links = [], []
        runel = []

        pend = []

        def flush():
            if buf:
                txt = "".join(buf)
                if "\uE001" in txt:
                    _m = _rx31.fullmatch(txt)
                    _ml = _rx32.fullmatch(txt) or \
                        _rx33.fullmatch(txt)
                    if _ml and not _m and not getattr(self, "in_cell", False):
                        self.blocks.append({"t": "eq", "latex": _ml.group("f") + " \\quad " + _rx23.sub("", _ml.group("n")), "display": True})
                        buf.clear()
                        links.clear()
                        runel.clear()
                        if pend:
                            self.blocks.extend(pend)
                            pend.clear()
                        return
                    if _m and not getattr(self, "in_cell", False):
                        self.blocks.append({"t": "eq", "latex": _m.group(1), "display": True})
                        buf.clear()
                        links.clear()
                        runel.clear()
                        if pend:
                            self.blocks.extend(pend)
                            pend.clear()
                        return
                    txt = _rx34.sub(lambda m: "$" + m.group(1) + "$", txt)
                    buf[:] = [txt]
                n0 = len(self.blocks)
                if _hc_br():
                    _raw, txt = txt, _rx23.sub(" ", txt)
                    if _on() and not links and not getattr(self, "in_cell", False) and hconv_html("brlist") and self._brlist(txt, _raw):
                        pass
                    elif self.flat and not getattr(self, "in_cell", False) and _hc("emlbrlist") and self._brlist_mail(txt, links):
                        pass
                    elif self.flat and not getattr(self, "in_cell", False) and _hc("mailbr") and BRMARK in txt:
                        for part in re.split(r"(?:\s*%s){2,}\s*|\s*\ue000\s*" % BRMARK, txt):
                            part = mail_lines(part)
                            self.para(part, [x for x in links if x[0] and x[0].strip() in part])
                    elif _wh("brpara") and (not getattr(self, "in_cell", False) or _on() and hconv_html("brwrap") and not any(self.BRBUL.match(x.strip()) for x in txt.split(BRMARK))) and re.search(r"%s\s*%s" % (BRMARK, BRMARK), txt):
                        for part in re.split(r"(?:\s*%s){2,}\s*" % BRMARK, txt):
                            part = re.sub(r" *%s *" % BRMARK, "\n" if getattr(self, "in_cell", False) else " ", part)
                            self.para(_rx35.sub("\n", part).strip(), [x for x in links if x[0] and x[0].strip() in part])
                    else:
                        txt = re.sub(r" *%s *" % BRMARK, "\n" if getattr(self, "in_cell", False) else " ", txt)
                        self.para(_rx35.sub("\n", txt).strip(), list(links))
                else:
                    self.para(_rx23.sub(" ", txt), list(links))
                if self.cas is not None and len(self.blocks) == n0 + 1 and el.tag.lower() in ("p", "div") and not self.blocks[-1].get("list") and \
                        self.blocks[-1].get("t") == "p" and self.blocks[-1].get("role", "paragraph") == "paragraph":
                    self._glyph_item(el, self.blocks[-1])
                if _on() and len(self.blocks) == n0 + 1 and not self.flat and not getattr(self, "in_cell", False) and el.tag in ("p", "div", "center", "font", "b", "strong", "span", "td") and hconv_html("headfam"):
                    from .webctl import line_face
                    self.blocks[-1]["_face"] = line_face(self, el) if _rx23.sub("", "".join(el.itertext())) == _rx23.sub("", self.blocks[-1].get("text", "")) else None
                if len(self.blocks) > n0 and self.css:
                    st = self.style_of(el, run=runel, tot=len(_rx23.sub("", self.blocks[-1].get("text", "")))) if getattr(self, "epub", False) else self.style_of(el)
                    _fc = self.blocks[-1].get("_face")
                    if _fc and _fc[1] and not st.get("size"):
                        st = dict(st, size=_fc[1], bold=st.get("bold") or _fc[3])
                    if st:
                        self.blocks[-1]["style"] = {"size": st.get("size", 12.0), "bold": st.get("bold", False)}
                    if getattr(self, "epub", False) and _hc("epubbare") and runel and (not st.get("size") or (_hc("epubbare2") and st.get("size", 0) > 12.5)) and not st.get("bold") and \
                            el.tag.lower() in ("div", "section", "article", "body", "main") and len(self.blocks[-1].get("text", "")) <= 80 and \
                            all(isinstance(rc.tag, str) and rc.tag.lower() == "span" and rc.get("class") for rc in runel) and \
                            not _rx36.search(self.blocks[-1].get("text", "")):
                        _nx = runel[-1].getnext()
                        while _nx is not None and not isinstance(_nx.tag, str):
                            _nx = _nx.getnext()
                        if _nx is not None and isinstance(_nx.tag, str) and _nx.tag.lower() in ("p", "div", "ul", "ol", "table", "blockquote") and \
                                "".join(_nx.itertext()).strip() and not (runel[0].getprevious() is None and (el.text or "").strip()):
                            self.blocks[-1]["style"] = {"size": st.get("size", 12.0), "bold": True}
                    if getattr(self, "epub", False) and _hc("epubtoclink") and runel:
                        _lt = 0
                        for rc in runel:
                            for a in ([rc] if rc.tag == "a" else []) + ([x for x in rc.iter("a") if x is not rc] if rc.tag != "a" else []):
                                hr = (a.get("href") or "").strip().lower()
                                if hr and not _rx37.match(hr):
                                    _lt += len(_rx23.sub("", "".join(a.itertext())))
                        if _lt and _lt >= 0.9 * len(_rx23.sub("", self.blocks[-1].get("text", ""))):
                            self.blocks[-1]["_toclink"] = True
                    if st and (st.get("indent") or 0) < 0 and (st.get("mleft") or 0) > 0 and el.tag.lower() == "p" \
                            and hconv_html("hang") and not self.blocks[-1].get("list") and \
                            not (getattr(self, "epub", False) and _hc("epubhang") and abs((st.get("mleft") or 0) + (st.get("indent") or 0)) <= 3 and not _rx38.match(self.blocks[-1].get("text", ""))):
                        ms = sorted({round(v["mleft"], 1) for v in self.css.values()
                                     if (v.get("indent") or 0) < 0 and (v.get("mleft") or 0) > 0})
                        lv = ms.index(round(st["mleft"], 1)) if round(st["mleft"], 1) in ms else 0
                        b = self.blocks[-1]
                        mo = _rx39.match(b["text"])
                        b["list"] = {"level": lv, "ordered": bool(mo), "marker": mo.group(1) if mo else "•",
                                     "explicit": True}
                buf.clear()
                links.clear()
                runel.clear()
            if pend:
                self.blocks.extend(pend)
                pend.clear()
        if el.text and el.text.strip():
            buf.append(el.text)
        for c in el:
            if not isinstance(c.tag, str):
                if c.tail and c.tail.strip():
                    buf.append(c.tail)
                continue
            t = c.tag.lower()
            if t == "button" and _on() and hconv_html("btnhead") and not _hidden(c) and \
                    any(True for _ in c.iter("h1", "h2", "h3", "h4", "h5", "h6")):
                flush()
                for hh in list(c.iter("h1", "h2", "h3", "h4", "h5", "h6")):
                    lk = []
                    n0 = len(self.blocks)
                    self.para(self.inline_text(hh, lk).replace("\n", " "), lk, outline=int(hh.tag[1]))
                    if len(self.blocks) > n0:
                        self.heads.append((hh, int(hh.tag[1])))
                        self.hidx[id(hh)] = n0
            elif t == "button" and _on() and hconv_html("btntoggle") and not self.flat and not _hidden(c) and _toggle_label(c):
                flush()
                lk = []
                lab = _rx40.sub("", self.inline_text(c, lk).replace("\n", " ").strip())
                self.para(lab, lk)
            elif t == "input" and not self.flat and hconv_html("checkbox") and (c.get("type") or "").lower() == "checkbox" and not _hidden(c) and not getattr(self, "in_cell", False) and not _in_cell(c):
                buf.append("[x] " if c.get("checked") is not None and (c.get("checked") or "").lower() != "false" else "[ ] ")
            elif t in DROP or _hidden(c):
                pass
            elif (_sem(c) & NOTE_BODY or _sem(c) & NOTE_LIST) and not (getattr(self, "epub", False) and not _sem(c) & NOTE_BODY and c.tag.lower() in ("section", "div") and _hc("epubnotes") and c.xpath(".//h1|.//h2|.//h3|.//h4|.//h5|.//h6") and _rear_mark(c)):
                flush()
                self.notes(c)
            elif t in CHROME and not (t == "nav" and getattr(self, "navdoc", False)) and not (_STATE["soft"] and t == "footer" and not _STATE.get("softfoot")) and not (t == "header" and _content_header(c, el)) and not (t == "aside" and _content_aside(c, el)) and not (t == "footer" and _content_footer(c)) and not (getattr(self, "epub", False) and t in ("header", "footer") and el.tag.lower() != "body" and hconv_html("epubsect")):
                flush()
                txt = " ".join(x.strip() for x in c.itertext() if x.strip())
                if txt:
                    self.chrome.append({"t": "p", "text": txt[:2000], "role": CHROME[t], "style": {}})
            elif _rx41.fullmatch(t):
                flush()
                lk = []
                n0 = len(self.blocks)
                if _wh("permalink"):
                    for _pa in [x for x in c.iter("a") if (x.get("href") or "").startswith("#") and "".join(x.itertext()).strip()
                                and not any(ch.isalnum() for ch in "".join(x.itertext()))]:
                        _pa.drop_tree()
                _ht = self.inline_text(c, lk).replace("\n", " ")
                if _on() and hconv_html("crumbhead") and len(lk) >= 2 and sum(len(x[0]) for x in lk) >= 0.9 * len(_ht.strip()) \
                        and not (_hc("crumbcard") and not _crumb_like(c, lk, _ht)):
                    self.para(_ht, lk)
                    continue
                if len(lk) == 1 and not getattr(self, "epub", False) and _hc("hlinkonly") and sum(len(x[0]) for x in lk) >= 0.9 * len(_ht.strip()) \
                        and _in_nav(c):
                    self.para(_ht, lk)
                    continue
                self.para(_ht, lk, outline=int(t[1]))
                if len(self.blocks) > n0:
                    self.heads.append((c, int(t[1])))
                    self.hidx[id(c)] = n0
                self.blocks.extend(self.pictures(c))
            elif (self.flat or _wh("msolist")) and t == "p" and _rx42.search(c.get("style") or ""):
                flush()
                self.mso_item(c)
            elif t == "dl" and hconv_html("dl"):
                flush()
                self.dl(c, list_level)
            elif t in ("ul", "ol", "menu"):
                flush()
                if getattr(self, "epub", False) and _hc("epubnote") and t != "menu" and (_note_items(c) or c.get("data-atparser-rear")):
                    self.notes(c)
                else:
                    self.list(c, list_level)
            elif t == "table" and getattr(self, "epub", False) and _hc("epubreflist") and _numbered_table(c) is not None:
                flush()
                for num, td in _numbered_table(c):
                    lk = []
                    txt = self.inline_text(td, lk).replace("\n", " ").strip()
                    if txt:
                        mark = "%d." % num
                        self.blocks.append({"t": "p", "text": mark + " " + txt, "role": "paragraph", "style": {}, "links": lk or None,
                                            "list": {"level": list_level, "ordered": True, "marker": mark, "explicit": True}})
            elif t == "table" and _on() and not self.flat and not getattr(self, "in_cell", False) and hconv_html("onecell") and _stacked_cells(c, self.cas):
                flush()
                for td in _stacked_cells(c, self.cas):
                    self.walk(td, list_level)
            elif t == "table" and self.flat and _layout_table(c, self.cas):
                flush()
                for td in _own_cells(c):
                    self.walk(td, list_level)
                    flush()
            elif t == "table" and self.flat and _mail_split(c, self.cas):
                flush()
                import copy as _cp
                from lxml import etree as _et
                trs = [tr for tr in c.iter("tr") if _own_tbl(tr) is c]
                run = []

                def emit_run():
                    if not run:
                        return
                    nt = _et.Element("table")
                    for tr in run:
                        nt.append(_cp.deepcopy(tr))
                    tb = self.table(nt)
                    if tb:
                        self.blocks.append(tb)
                    run.clear()
                for tr in trs:
                    tds = [td for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th")]
                    if not tds:
                        continue
                    if len(tds) == 1 and (tds[0].get("colspan") or "1").isdigit() and int(tds[0].get("colspan") or 1) >= 2:
                        emit_run()
                        self.walk(tds[0], list_level)
                        flush()
                    else:
                        run.append(tr)
                emit_run()
            elif t == "table" and self._mt() and not getattr(self, "in_cell", False) and self._math_table(c) is not None:
                flush()
                _mtx = self._math_table(c)
                if len(self._mlabs) == 1 and _rx43.fullmatch(self._mlabs[0]):
                    _mtx += " \\quad " + _rx23.sub("", self._mlabs[0])
                    self._mlabs = []
                self.blocks.append({"t": "eq", "latex": _mtx, "display": True})
                for _lb in self._mlabs:
                    self.para(_lb, [])
            elif t == "table":
                flush()
                for c1 in (_split_spacer_table(c) if getattr(self, "epub", False) and _hc("epubtabsplit") else [c]):
                    tb = self.table(c1)
                    if tb:
                        self.blocks.append(tb)
            elif t == "figure" and _wh("figplain") and c.get("data-kind") is None and not any(
                    isinstance(d.tag, str) and d.tag.lower() in ("img", "svg", "picture", "video", "audio", "canvas", "object", "embed", "iframe", "image", "math")
                    for d in c.iterdescendants()):
                flush()
                self.walk(c, list_level)
            elif t == "figure":
                flush()
                imgs = list(c.iter("img"))
                cap = c.find("figcaption")
                alt = (imgs[0].get("alt") if imgs else None) or ("".join(cap.itertext()) if cap is not None and not (imgs and _wh("figcapp")) else "") or \
                    ("" if (imgs and cap is not None and _wh("figcapp")) else " ".join(x.strip() for x in c.itertext() if x.strip()))
                self.blocks.append({"t": "figure", "kind": c.get("data-kind") or "image", "alt": (alt or "").strip(),
                                    "src": imgs[0].get("src") if imgs else None})
                for tb in c.findall(".//table"):
                    t2 = self.table(tb)
                    if t2:
                        self.blocks.append(t2)
                if cap is not None and imgs and _wh("figcapp") and not (imgs[0].get("alt") or "").strip():
                    lk = []
                    ct = self.inline_text(cap, lk)
                    if ct and ct.strip():
                        self.para(ct.strip(), lk, role="caption")
                elif cap is not None and imgs and (imgs[0].get("alt") or "").strip() and _wh("figcap"):
                    lk = []
                    ct = self.inline_text(cap, lk)
                    if ct and ct.strip():
                        self.para(ct.strip(), lk, role="caption")
            elif t == "img":
                flush()
                alt = (c.get("alt") or c.get("title") or "").strip()
                self.blocks.append({"t": "figure", "kind": "image", "alt": "" if IMG_NAME.match(alt) else alt,
                                    "src": c.get("src")})
            elif t == "figcaption":
                flush()
                lk = []
                self.para(self.inline_text(c, lk), lk, role="caption")
            elif t == "pre":
                flush()
                txt = "".join(c.itertext()).strip("\n")
                if _on() and hconv_html("prefence"):
                    from .webctl import pre_text
                    txt = pre_text(c).strip("\n").rstrip()
                if txt.strip():
                    self.blocks.append({"t": "p", "text": txt, "role": "paragraph", "style": {"font": "monospace"},
                                        "pre": True})
                    if _on() and hconv_html("prefence") and not getattr(self, "in_cell", False):
                        from .webctl import code_language
                        _lg = code_language(c)
                        if _lg is not None:
                            self.blocks[-1].update(fence=_lg, **({"quoted": self._bqn} if getattr(self, "_bqn", 0) else {}))
            elif t == "hr":
                flush()
            elif t in BLOCK or t in ("li",) or (t == "nav" and getattr(self, "navdoc", False)) or (t == "header" and _content_header(c, el)) or (t == "aside" and _content_aside(c, el)) or (t == "footer" and _content_footer(c)) or (t in ("header", "footer") and el.tag.lower() != "body" and getattr(self, "epub", False) and hconv_html("epubsect")):
                flush()
                if t == "blockquote" and self.flat:
                    self._bqd = getattr(self, "_bqd", 0) + 1
                if t == "blockquote":
                    self._bqn = getattr(self, "_bqn", 0) + 1
                try:
                    self.walk(c, list_level)
                finally:
                    if t == "blockquote" and self.flat:
                        self._bqd -= 1
                    if t == "blockquote":
                        self._bqn -= 1
            elif not self.flat and ((t in ("a", "span") and _on()) or (_wh("wrapblock") and t not in ("br", "img", "wbr", "sub", "sup", "code", "ruby", "math", "time", "abbr", "q"))) and \
                    any(isinstance(d.tag, str) and d.tag.lower() in (("h1", "h2", "h3", "h4", "h5", "h6", "p", "ul", "ol", "table") + (("div", "blockquote", "pre", "dl", "figure", "section", "article") if _wh("wrapblock") else ()))
                        for d in c.iterdescendants()):
                flush()
                self.walk(c, list_level)
            elif t == "br" and _hc_br():
                buf.append(BRMARK)
            else:
                lk = []
                runel.append(c)
                _mdisp = self._mt() and t.split(":")[-1] == "math" and (c.get("display") or "").lower() == "block" and not getattr(self, "in_cell", False)
                if _mdisp:
                    flush()
                self._msent = self._mt()
                try:
                    s = self.inline_text(c, lk)
                finally:
                    self._msent = False
                if self.flat and not getattr(self, "in_cell", False) and "\n" in s and (_hc("emlbrlist") or _hc("mailbr")):
                    self._brm = True
                    try:
                        lk2 = []
                        s2 = self.inline_text(c, lk2)
                    finally:
                        self._brm = False
                    if _hc("mailbr"):
                        s, lk = s2, [(x[0].replace(BRMARK, " ").strip(),) + tuple(x[1:]) for x in lk2]
                    elif self._bullet_runs(re.split(r"\s*%s\s*" % BRMARK, s2)):
                        s, lk = s2, lk2
                if s and _hc("inlsp"):
                    raw = "".join(c.itertext())
                    lead = raw[:1].isspace()
                    _tail_sp = raw[-1:].isspace()
                    if not _tail_sp and getattr(self, "epub", False) and _hc("epublabel") and c.tag.lower() == "span" and \
                            _LABEL_SPAN.match(raw.strip()) and (c.tail or "")[:1].strip():
                        _tail_sp = True
                    buf.append((" " if lead and buf and not buf[-1].endswith((" ", "\n")) else "") + s + (" " if _tail_sp else ""))
                    links.extend(lk)
                elif s:
                    buf.append((" " if buf and not buf[-1].endswith((" ", "\n")) else "") + s + " ")
                    links.extend(lk)
                if _mdisp:
                    flush()
                for im in c.iter("img"):
                    alt = (im.get("alt") or "").strip()
                    pend.append({"t": "figure", "kind": "image", "alt": "" if IMG_NAME.match(alt) else alt,
                                 "src": im.get("src")})
                if pend and not s:
                    flush()
            if c.tail and c.tail.strip():
                buf.append(c.tail)
            elif c.tail and buf and _hc("inlsp"):
                buf.append(" ")
        flush()

    def pictures(self, el, but=()):
        return [{"t": "figure", "kind": "image", "alt": "" if IMG_NAME.match(im.get("alt") or "") else (im.get("alt") or "").strip(), "src": im.get("src")}
                for im in svgpic.inside(el) if not any(im is t for t in but) and not any(_hidden(e) for e in (im, *im.iterancestors()) if isinstance(e.tag, str))]

    def mso_item(self, c):
        if getattr(self, "in_cell", False) and self.cas is not None:
            lk = []
            txt = re.sub(r"\s+", " ", self.inline_text(LH.fromstring(etree.tostring(c)), lk).replace("\u00a0", " ")).strip()
            if txt:
                self.blocks.append({"t": "p", "text": txt, "role": "paragraph", "style": {}, "links": lk or None})
            return
        m = _rx45.search(c.get("style") or "")
        lid, lv = m.group(1), max(1, int(m.group(2))) - 1
        marker = ""
        clone = LH.fromstring(etree.tostring(c))
        for sp in list(clone.iter("span")):
            if _rx46.search(sp.get("style") or ""):
                marker = "".join(sp.itertext()).replace("\xa0", " ").strip()
                sp.drop_tree()
                break
        lk = []
        txt = self.inline_text(clone, lk).replace("\n", " ").strip()
        if not marker:
            mo = _rx47.match(txt)
            if mo:
                marker, txt = mo.group(1), txt[mo.end():]
        pics = self.pictures(clone)
        if not txt:
            self.blocks.extend(pics)
            return
        ordered = bool(_rx48.fullmatch(marker)) and len(marker) > 1
        cnt = getattr(self, "_mso_cnt", None)
        if cnt is None:
            cnt = self._mso_cnt = {}
        key = (lid, lv)
        for k in [k for k in cnt if k[0] == lid and k[1] > lv]:
            del cnt[k]
        cnt[key] = cnt.get(key, 0) + 1
        mark = marker if ordered else "\u2022"
        self.blocks.append({"t": "p", "text": (mark + " " + txt) if ordered else txt, "role": "paragraph", "style": {},
                            "links": lk or None, "list": {"level": lv, "ordered": ordered, "marker": mark, "explicit": True}})
        self._vl_mark(self.blocks[-1], c, lv)
        self.blocks.extend(pics)

    def dl(self, el, level):
        for c in el:
            if not isinstance(c.tag, str):
                continue
            t = c.tag.lower()
            if t in DROP or _hidden(c):
                continue
            if t == "div":
                self.dl(c, level)
            elif t == "dt":
                lk = []
                txt = self.inline_text(c, lk).replace("\n", " ")
                if not txt.strip():
                    continue
                if (not self.flat or _wh("maildtplain")) and (_on() or self.flat or (getattr(self, "epub", False) and hconv_html("epubdtplain"))) and _hc("dtplain") and _kv_label(c, txt):
                    from .. import trace as _tr
                    _tr.fire("dtplain", txt[:80])
                    self.para(txt, lk)
                    if _on() and self.blocks:
                        self.blocks[-1]["_term"] = True
                    continue
                if getattr(self, "epub", False) and _hc("epubdt"):
                    _tt, _lkn = _node_text_len(c)
                    if _tt and _lkn >= 0.5 * _tt and len(txt.strip()) <= 120:
                        self.para(txt, lk)
                        continue
                    anc = set(c.iterancestors())
                    ph = next(((h, lv) for h, lv in reversed(self.heads) if h.getparent() in anc and h.getparent() is not c.getparent()), None)
                else:
                    anc = set(c.iterancestors())
                    peer = c.getparent() if _on() and hconv_html("dtpeer") else None
                    ph = next(((h, lv) for h, lv in reversed(self.heads) if h.getparent() in anc and not (h.tag == "dt" and h.getparent() is peer)), None)
                par = ph[1] if ph else None
                if par is None:
                    par = min((lv for _, lv in self.heads), default=0)
                lv = min(6, par + 1)
                if ph and _hc("dtsib"):
                    i = self.hidx.get(id(ph[0]))
                    if i and self.blocks[i - 1].get("outline") == ph[1] - 1:
                        lv = ph[1]
                n0 = len(self.blocks)
                self.para(txt, lk, outline=lv)
                if len(self.blocks) > n0:
                    self.heads.append((c, lv))
            elif t == "dd":
                tot, lkn = _node_text_len(c)
                if tot and lkn >= 0.5 * tot:
                    kids = [k for k in c if isinstance(k.tag, str) and k.tag.lower() in ("p", "div", "li") and not _hidden(k)]
                    for it in kids or [c]:
                        lk = []
                        txt = self.inline_text(it, lk).replace("\n", " ")
                        if txt.strip():
                            self.blocks.append({"t": "p", "text": txt, "role": "paragraph", "style": {}, "links": lk or None,
                                                "list": {"level": level, "ordered": False, "marker": "•", "explicit": True}})
                else:
                    self.walk(c, level)
            else:
                self.walk(c, level)

    def list(self, el, level):
        ordered = el.tag.lower() == "ol"
        n = int(el.get("start", "1") or 1) - 1 if ordered else 0
        fmt = OLTYPE.get(el.get("type", "1"), "DIGIT") if not _wh("oldigit") else "DIGIT"
        _ind = {}
        if self.cas is None and not self.flat and hconv_html("indentdepth"):
            _lis = [x for x in el if isinstance(x.tag, str) and x.tag.lower() == "li"]
            _vals = {id(x): (self.indent_of(x) or 0.0) for x in _lis}
            _dist = sorted({round(v, 1) for v in _vals.values()})
            if len(_dist) >= 2:
                _ind = {k: _dist.index(round(v, 1)) for k, v in _vals.items()}
        _alone = self.labels is not None and sum(1 for x in el if x.tag == "li") == 1
        for li in el:
            if isinstance(li.tag, str) and li.tag.lower() in ("ul", "ol") and (self.flat or _wh("ulinul")):
                self.list(li, level + 1)
                continue
            if not isinstance(li.tag, str) or li.tag.lower() != "li":
                continue
            if _on() and hconv_html("lihead") and any(
                    not any(a.tag in ("ul", "ol", "table") for a in h.iterancestors() if a is not li and li in a.iterancestors())
                    for h in li.iter("h1", "h2", "h3", "h4", "h5", "h6")):
                self.walk(li, level)
                continue
            n += 1
            if ordered and self.cas is not None and (li.get("value") or "").strip().lstrip("-").isdigit():
                n = int(li.get("value"))
            sub = [c for c in li if isinstance(c.tag, str) and c.tag.lower() in ("ul", "ol")]
            if _wh("lidiv"):
                sub = _own_lists(li)
            blocks_inside = [c for c in li if isinstance(c.tag, str) and c.tag.lower() in ("p", "div", "table", "pre")]
            clone = LH.fromstring(etree.tostring(li))
            for s in list(clone):
                if isinstance(s.tag, str) and s.tag.lower() in ("ul", "ol", "table"):
                    s.drop_tree()
            if _wh("lidiv"):
                for s in _own_lists(clone):
                    s.drop_tree()
            deep_tbl = []
            if _wh("litable"):
                for tb in [x for x in clone.iter("table") if not any(isinstance(a.tag, str) and a.tag.lower() in ("table", "ul", "ol") for a in x.iterancestors() if a is not clone and clone in a.iterancestors())]:
                    deep_tbl.append(tb)
                src_tbls = [x for x in li.iter("table") if not any(isinstance(a.tag, str) and a.tag.lower() in ("table", "ul", "ol") for a in x.iterancestors() if a is not li and li in a.iterancestors())]
                for tb in deep_tbl:
                    tb.drop_tree()
            lk = []
            conts = []
            _pics, _taken = {}, []
            if _on() and hconv_html("looselist"):
                from .webctl import open_boxes
                open_boxes(clone)
            if _on() and hconv_html("lifig"):
                from .webctl import item_pictures
                for x in item_pictures(clone):
                    top = x
                    while top.getparent() is not clone:
                        top = top.getparent()
                    while top is not None and not (isinstance(top.tag, str) and top.tag.lower() in ("p", "div", "blockquote", "pre")):
                        top = top.getprevious()
                    _pics.setdefault(top, []).append(_Pic(x))
                for v in _pics.values():
                    for x in v:
                        if x.el.tag == "figure":
                            x.el.drop_tree()
                        else:
                            _taken.append(x.el)
            _tags = ("p", "div", "blockquote", "pre", *(["figure"] if self.pictures(clone, _taken) else []))
            _bc = [x for x in clone if isinstance(x.tag, str) and x.tag.lower() in _tags and not _hidden(x)] if _wh("licont") else []
            if _bc:
                _bt = []
                for x in _bc:
                    _lk = []
                    _cd = self._item_code(x) if _on() else None
                    _it = self.inline_text(x, _lk).replace("\n", " ") if _cd is None else _cd
                    _bt.extend([("", [], self.pictures(x, _taken)), (_it, _lk, [])] if x.tag == "figure" else [(_it, _lk, self.pictures(x, _taken))])
                    _bt += [(y, [], []) for y in _pics.get(x, ())]
                    x.drop_tree()
                own, pics = self.inline_text(clone, lk).replace("\n", " "), self.pictures(clone, _taken)
                if own.strip():
                    txt, conts = own, [t for t in _bt if t[0].strip() or t[2]]
                else:
                    lk = []
                    _bt = [t for t in _bt if t[0].strip() or t[2]]
                    _at = next((i for i, t in enumerate(_bt) if t[0].strip() and not isinstance(t[0], _Pic)), None)
                    txt = ""
                    if _at is not None:
                        txt, lk = _bt[_at][:2]
                        txt = txt.replace("\n", " ")
                        pics += [im for t in _bt[:_at + 1] for im in t[2]]
                        _bt = [t for t in _bt[:_at] if t[0].strip()] + _bt[_at + 1:]
                    conts = _bt
            else:
                txt, pics = self.inline_text(clone, lk).replace("\n", " "), self.pictures(clone, _taken)
            conts = [(y, [], []) for y in _pics.get(None, ())] + conts
            _lab = self.labels.of(li, el, n, _alone) if self.labels is not None else None
            if txt.strip() and _lab:
                _own = _rx23.sub(" ", txt).strip()
                self.blocks.append({"t": "p", "text": _own if _own.startswith(_lab) else _lab + " " + _own, "role": "paragraph", "style": {}, "links": lk or None,
                                    "list": {"level": level + _ind.get(id(li), 0), "ordered": False, "marker": "•", "explicit": True}})
                self._vl_mark(self.blocks[-1], li, level)
            elif txt.strip():
                mark = (numfmt.fmt(n, fmt) + ".") if ordered else "•"
                self.blocks.append({"t": "p", "text": (mark + " " + txt) if ordered else txt, "role": "paragraph",
                                    "style": {}, "links": lk or None,
                                    "list": {"level": level + _ind.get(id(li), 0), "ordered": ordered, "marker": mark, "explicit": True}})
                self._vl_mark(self.blocks[-1], li, level)
                if li.get("data-atparser-toc"):
                    self.blocks[-1]["_tocnest"] = True
            self.blocks.extend(pics)
            for ct, clk, cpics in conts:
                if isinstance(ct, _Pic):
                    self._pic(ct.el)
                    continue
                if ct.strip():
                    self.blocks.append({"t": "p", "text": ct.strip(), "role": "paragraph", "style": {}, "links": clk or None,
                                        "list": {"level": level + _ind.get(id(li), 0), "ordered": False, "marker": "", "explicit": True, "cont": True}})
                    if isinstance(ct, _Code):
                        self.blocks[-1].update(text=str(ct), pre=True, fence=ct.lang)
                    self._vl_mark(self.blocks[-1], li, level)
                self.blocks.extend(cpics)
            for c in (src_tbls if _wh("litable") else [x for x in li if isinstance(x.tag, str) and x.tag.lower() == "table"]):
                tb = self.table(c)
                if tb:
                    self.blocks.append(tb)
            for s in sub:
                self.list(s, level + 1 + _ind.get(id(li), 0))
            del blocks_inside

    def _pic(self, e):
        import copy
        d = LH.Element("div")
        e = copy.deepcopy(e)
        e.tail = None
        d.append(e)
        self.walk(d)

    def _item_code(self, x):
        if not hconv_html("prefence") or getattr(self, "in_cell", False):
            return None
        from .webctl import code_language, only_code, pre_text
        p = only_code(x)
        lang = code_language(p) if p is not None else None
        if lang is None:
            return None
        r = _Code(pre_text(p).strip("\n").rstrip())
        r.lang = lang
        return r

    def table(self, tbl):
        if _on() and not self.flat and _hc("htmlmobdup"):
            _drop_mobdup(tbl)
        rows = []
        for tr in tbl.iter("tr"):
            p = tr.getparent()
            while p is not None and p.tag not in ("table",):
                p = p.getparent()
            if p is not tbl:
                continue
            rows.append(tr)
        grid, occ = [], {}
        for r, tr in enumerate(rows):
            c = 0
            row = []
            for td in tr:
                if not isinstance(td.tag, str) or td.tag.lower() not in ("td", "th"):
                    continue
                while (r, c) in occ:
                    c += 1
                try:
                    rs = max(1, int(td.get("rowspan", "1") or 1))
                    cs = max(1, int(td.get("colspan", "1") or 1))
                except ValueError:
                    rs = cs = 1
                rs = min(rs, len(rows) - r)
                w = Walker(self.css, self.base, self.flat)
                w.cssind = self.cssind
                w.cas = self.cas
                w.labels = self.labels
                w.in_cell = True
                w.walk(td)
                _cell = {"r": r, "c": c, "rs": rs, "cs": cs, "header": td.tag.lower() == "th", "kids": w.blocks}
                if _hidden(tr) or (tr.getparent() is not None and tr.getparent() is not tbl and _hidden(tr.getparent())):
                    _cell["hrow"] = True
                row.append(_cell)
                for a in range(rs):
                    for b in range(cs):
                        occ[(r + a, c + b)] = True
                c += cs
            grid.append(row)
        if not any(grid):
            return None
        if _on() and not self.flat and hconv_html("emptyrow"):
            grid = _drop_empty_rows(grid)
            if not any(grid):
                return None
        if _on() and not self.flat and hconv_html("emptycol"):
            grid = _drop_empty_cols(grid)
        cap = tbl.find("caption")
        if cap is not None and _on() and not self.flat and hconv_html("capvis") and (_hidden(cap) or _cap_hidden_style(cap) or (
                self.blocks and self.blocks[-1].get("t") == "p" and _rx44.sub("", self.blocks[-1].get("text", "")).lower() ==
                _rx44.sub("", "".join(cap.itertext())).lower())):
            cap = None
        t = {"t": "table", "rows": [g for g in grid], "ncols": max((x["c"] + x["cs"] for g in grid for x in g), default=0),
             "kind": "html"}
        if cap is not None and "".join(cap.itertext()).strip():
            t["caption"] = {"text": " ".join("".join(cap.itertext()).split()), "side": "TOP"}
        if _wh("ruledtab") and _ruled(tbl, self.cas):
            t["ruled"] = True
        return t


MOB_CLS = _rx49


def _drop_mobdup(tbl):
    for tr in tbl.iter("tr"):
        tds = [td for td in tr if isinstance(td.tag, str) and td.tag.lower() in ("td", "th")]
        if len(tds) < 3:
            continue
        for td in tds:
            for x in list(td.iter("div", "span", "p", "ul")):
                if x.getparent() is None or not MOB_CLS.search(x.get("class") or ""):
                    continue
                others = {_rx23.sub("", "".join(o.itertext())).lower() for o in tds if o is not td}
                others.discard("")
                parts = [_rx23.sub("", p).lower() for p in _rx50.split(" ".join(x.itertext()) if False else "|".join(t.strip() for t in x.itertext() if t.strip()))]
                parts = [p for p in parts if p and not _rx44.fullmatch(p)]
                if len(parts) < 2:
                    continue
                hit = sum(1 for p in parts if p in others or any(p.endswith(o) and len(o) >= 1 for o in others))
                if hit >= 2 and hit >= 0.6 * len(parts):
                    x.drop_tree()


def _cap_hidden_style(cap):
    st = (cap.get("style") or "").replace(" ", "").lower()
    return "display:none" in st or "visibility:hidden" in st or "font-size:0" in st or "clip:rect" in st or "text-indent:-" in st


def _drop_empty_cols(grid):
    if len(grid) < 3:
        return grid
    cells = [c for g in grid for c in g]
    ncol = max((c["c"] + c["cs"] for c in cells), default=0)

    def empty(cell):
        return not any((k.get("t") == "p" and k.get("text", "").strip()) or k.get("t") in ("figure", "table") for k in cell["kids"])
    drop = []
    for ci in range(ncol):
        col = [c for c in cells if c["c"] <= ci < c["c"] + c["cs"]]
        if len(col) == len(grid) and all(c["c"] == ci and c["cs"] == 1 and c["rs"] == 1 and empty(c) for c in col):
            drop.append(ci)
    if not drop or ncol - len(drop) < 2:
        return grid
    new = []
    for g in grid:
        row = []
        for c in g:
            if c["c"] in drop:
                continue
            c["c"] -= sum(1 for d in drop if d < c["c"])
            row.append(c)
        new.append(row)
    return new


def _drop_empty_rows(grid):
    def empty(cell):
        return not any((k.get("t") == "p" and k.get("text", "").strip()) or k.get("t") in ("figure", "table") for k in cell["kids"])
    keep = []
    _sp = set()
    for g in grid:
        for c in g:
            _sp.update(range(max(c["r"] + 1, 0), min(c["r"] + c["rs"], len(grid))))
    for ri, row in enumerate(grid):
        spanned = ri in _sp
        if row and all(empty(c) and c["rs"] == 1 for c in row) and not spanned:
            continue
        keep.append(row)
    if len(keep) == len(grid) or len(keep) < 2:
        return grid
    new, nr = [], 0
    for row in keep:
        old_r = row[0]["r"] if row else None
        nr_row = len(new)
        for c in row:
            c["r"] = nr_row
        new.append(row)
    return new


POS = _rx51
NEG = _rx52


MODIFIER_W = {"no", "without", "has", "with", "hide", "hidden", "show", "is", "not", "disable", "disabled", "remove", "hide"}
MODIFIER = _rx53
LAYOUT_MOD = _rx54


TOP_MOD = _rx55
TOP_CHROME = _rx56


def _neg(hint):
    if not _on():
        return NEG.search(hint)
    for tok in hint.split():
        if _rx57.fullmatch(tok) and hconv_html("cardfoot"):
            continue
        for m in NEG.finditer(" " + tok):
            w0, w1 = m.start(2) - 1, m.end(2) - 1
            if m.group(2).lower() == "top" and w0 > 0 and hconv_html("topmod") and TOP_MOD.search(tok[:w0]) and not TOP_CHROME.search(tok[:w0]):
                continue
            if MODIFIER.search(tok[:w0]):
                continue
            rest = tok[w1:].lstrip("-_0123456789")
            if (w0 == 0 or not rest) or not LAYOUT_MOD.search(tok):
                return m
    return None


def _hint(x):
    cls = x.get("class") or ""
    if _on() and "-" in cls:
        cls = " ".join(c for c in cls.split() if c.split("-")[0].lower() not in BUILDER_PRE or "-" not in c)
    if _on() and hconv_html("camel"):
        from .webctl import name_words
        return name_words(cls + " " + _idword(x))
    return cls + " " + _idword(x)


def _idword(x):
    return "" if x.get("data-atparser-address") else x.get("id") or ""


def _node_text_len(el):
    t = 0
    lk = 0
    for x in el.iter():
        if not isinstance(x.tag, str):
            continue
        tag = x.tag.lower()
        if tag in DROP:
            continue
        n = len((x.text or "").strip())
        t += n
        if tag == "a":
            lk += len(" ".join(x.itertext()).strip())
        t += len((x.tail or "").strip())
    return t, min(lk, t)


def _subtree_raw(root):
    nodes = list(root.iter())
    M = {}
    for x in reversed(nodes):
        m = M.get(x)
        if m is None:
            m = M[x] = [0, 0]
        if isinstance(x.tag, str) and x.tag.lower() not in DROP:
            m[0] += len((x.text or "").strip()) + len((x.tail or "").strip())
            if x.tag.lower() == "a":
                m[1] += len(" ".join(x.itertext()).strip())
        if x is not root:
            pm = M.get(x.getparent())
            if pm is None:
                pm = M[x.getparent()] = [0, 0]
            pm[0] += m[0]
            pm[1] += m[1]
    return M


def _data_grid(table, L):
    """-> the cells of a table that holds data in rows and columns (not one that lays the page out), else none."""
    rows = [tr for tr in table.iter("tr") if next(tr.iterancestors("table"), None) is table]
    cells = [[c for c in tr if c.tag in ("td", "th")] for tr in rows]
    multi = [r for r in cells if len(r) >= 2]
    headed = any(c.tag == "th" for r in multi for c in r) or any(x.tag in ("thead", "caption") for x in table)
    if len(multi) < (2 if headed else 3):
        return set()
    return {c for r in multi for c in r}


def _in_grid(el, grids, L):
    """True for a cell of a data table and for anything inside one: a long value there is not the page's article. A table
    whose other cells are mostly links is a menu beside a text, which is a page layout."""
    for a in [el] + list(el.iterancestors()):
        if a.tag not in ("td", "th"):
            continue
        table = next(a.iterancestors("table"), None)
        if table is None:
            continue
        if table not in grids:
            grids[table] = _data_grid(table, L)
        if a in grids[table]:
            t, lk = L[table]
            t, lk = t - L[a][0], lk - L[a][1]
            if 2 * lk <= t:
                return True
    return False


def main_content(body):
    _L = _subtree_raw(body)
    total, tlk = _L[body][0], min(_L[body][1], _L[body][0])
    page_txt = max(1, total - tlk)
    best, best_s, grids = None, 0.0, {}
    for el in body.iter("div", "section", "td", "article", "main"):
        hint = _hint(el) + " " + (el.get("role") or "")
        if _neg(hint) and not POS.search(hint):
            continue
        t, lk = _L[el]
        lk = min(lk, t)
        own = t - lk
        if own < 0.4 * page_txt:
            continue
        if _on() and hconv_html("mainshare") and t < float(os.environ.get("EXP_MS", "0.5")) * total:
            continue
        ld = lk / t if t else 1.0
        s = own * (1 - ld) / (1 + 0.15 * (t / max(1, own) - 1))
        if POS.search(hint):
            s *= 1.25
        if s > best_s and not (_on() and _in_grid(el, grids, _L)):
            best, best_s = el, s
    return best


def _widen_main(body, main):
    cand = main_content(body)
    if cand is None or cand is main:
        return main
    tm, lm = _node_text_len(main)
    tc, lc = _node_text_len(cand)
    if not ((tc - lc) >= 150 and (tm - lm) * 3 <= (tc - lc)):
        return main
    if main in cand.iterdescendants():
        return cand
    anc = set(main.iterancestors())
    for a in cand.iterancestors():
        if a in anc:
            return a if a.tag != "html" else main
    return main


HEAD_NEG = _rx58


BUILDER_PRE = {"elementor", "wpb", "vc", "et", "fusion", "fl", "brxe", "uagb", "uael", "avia", "av", "kc", "tve", "tcb", "jet", "qodef", "cmsmasters", "themify", "sow", "siteorigin"}


def head_chrome(x):
    for v in ((x.get("class") or "").split() + [_idword(x)]):
        if _hc("metachrome") and "__" not in v and _rx59.search(v):
            return True
        toks = [t for t in _rx60.split(v) if t]
        if _on() and len(toks) >= 2 and toks[-1].lower() == "footer" and toks[-2].lower() in ("card", "panel") and hconv_html("cardfoot"):
            continue
        if len(toks) >= 2 and HEAD_NEG.match(toks[-1]) and not (_on() and toks[-2].lower() in MODIFIER_W):
            if toks[-1].lower() == "widget" and toks[0].lower() in BUILDER_PRE and _on():
                continue
            return True
    return False


FILE_LINK = _rx61


def _has_main(body):
    return any(True for _ in body.iter("main", "article"))


def _content_aside(c, parent):
    if not _wh("asidebody"):
        return False
    if any(isinstance(a.tag, str) and a.tag.lower() in ("td", "th") for a in c.iterancestors()):
        return True
    if (_STATE.get("epub") or _STATE.get("webflat")) and hconv_html("epubaside"):
        _t = len(re.sub(r"\s+", "", "".join(c.itertext())))
        _l = sum(len(re.sub(r"\s+", "", "".join(x.itertext()))) for x in c.iter("a"))
        return _t > 0 and _l < 0.9 * _t
    if not any(isinstance(a.tag, str) and a.tag.lower() in ("article", "main", "section") for a in c.iterancestors()) and \
            not any(isinstance(x.tag, str) and x.tag.lower() in ("p", "h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "table", "blockquote", "pre", "dl")
                    and len("".join(x.itertext()).strip()) >= 20 for x in list(c.itersiblings()) + list(c.itersiblings(preceding=True))):
        return False
    if hconv_html("asideflow"):
        _t = len(re.sub(r"\s+", "", "".join(c.itertext())))
        _l = sum(len(re.sub(r"\s+", "", "".join(x.itertext()))) for x in c.iter("a"))
        if _t >= 12 and _l <= 0.1 * _t and not c.xpath(".//form|.//input|.//button|.//nav"):
            return True
    return _content_header(c, parent, True)


_FOOT_CHROME = _re_hoist.compile(r"(^|[\s_-])(share|sharing|sns|social|related|tags?|tagcloud|categor(?:y|ies)|cat-links|comments?|nav|navi|navigation|pager|pagination|copyright|legal|sitemap|newsletter|subscribe)($|[\s_-])", 2)
_FOOT_LEGAL = _re_hoist.compile(r"사업자\s*등록\s*번호|통신\s*판매업|개인정보\s*(?:처리|취급)\s*방침|이용\s*약관|저작권|privacy\s+policy|terms\s+of\s+(?:use|service)|cookie", 2)


_POSWORD = {"side", "sidebar", "aside", "quick", "banner", "header", "head", "top", "foot", "footer"}
_BOXLABEL = _re_hoist.compile(r"\W*(?:top|back to top|go to top|ads?|advertisements?|sponsored|menu|search|close|skip.*|\uad11\uace0|\ub9e8\s*\uc704\ub85c|\uc704\ub85c|\uba54\ub274|\uac80\uc0c9|\ub2eb\uae30|\ubaa9\ub85d|\uc774\uc804|\ub2e4\uc74c)\W*", 2)


def _plain_box(x, hint):
    if not (_on() and hconv_html("plainbox")) or x.tag in ("a", "button", "nav", "ul", "ol"):
        return False
    words = {w for v in hint.split() for w in _rx60.split(v.lower()) if w}
    if not words & _POSWORD or any(NEG.search(" " + w) and w not in _POSWORD for w in words) or _FOOT_CHROME.search(hint):
        return False
    if not any(isinstance(a.tag, str) and (a.tag.lower() in ("main", "article") or (a.get("role") or "").lower() == "main") for a in x.iterancestors()):
        return False
    if any(True for _ in x.iter("button", "input", "select", "textarea", "form", "nav", "iframe", "ins")):
        return False
    t = _rx23.sub(" ", "".join(x.itertext())).strip()
    links = list(x.iter("a"))
    if links:
        lk = sum(len(_rx23.sub(" ", "".join(a.itertext())).strip()) for a in links)
        if len(links) > 2 or lk > 0.5 * len(t) or len(t) - lk < 10 or any((a.get("href") or "#").strip().lower().startswith(("#", "javascript:")) for a in links):
            return False
    return 2 <= len(t) <= 600 and any(ch.isalpha() for ch in t) and not _BOXLABEL.fullmatch(t) and not COPYRIGHT.search(t) and not _FOOT_LEGAL.search(t)


def _headed_list(x, links):
    if not (_on() and hconv_html("headlinks")) or x.tag not in ("ul", "ol"):
        return False
    h = x.getprevious()
    while h is not None and not isinstance(h.tag, str):
        h = h.getprevious()
    if h is None or h.tag not in ("h2", "h3", "h4", "h5", "h6") or (h.tail or "").strip():
        return False
    ht = "".join(h.itertext()).strip()
    if not ht or _HEADMENU.search(ht) or sum(len("".join(a.itertext()).strip()) for a in h.iter("a")) > 0.5 * len(ht):
        return False
    same = sum(1 for a in links if (a.get("href") or "#").strip().lower().startswith(("#", "javascript:")))
    return same <= 0.5 * len(links) and not any(isinstance(a.tag, str) and a.tag.lower() in ("nav", "aside", "header", "footer") for a in x.iterancestors())


_HEADMENU = _re_hoist.compile(r"menu|navigation|contents|on this page|share|follow|tags?\b|categor|archive|recent|popular|related|links?\b|language|\uba54\ub274|\ubaa9\ucc28|\ucc28\ub840|\ubc14\ub85c\uac00\uae30|\uacf5\uc720|\ud0dc\uadf8|\uce74\ud14c\uace0\ub9ac|\uad00\ub828|\ucd5c\uadfc|\uc778\uae30|\ub9c1\ud06c|\uc5b8\uc5b4", 2)


def _content_footer(c):
    if not _wh("artfoot"):
        return False
    own = next((a for a in c.iterancestors() if isinstance(a.tag, str) and a.tag.lower() in ("article", "section", "blockquote", "aside", "nav", "body")), None)
    if own is None or own.tag.lower() not in ("article", "section", "blockquote"):
        return False
    if any(True for _ in c.iter("nav", "form", "input", "button", "select", "textarea")) or any(_FOOT_CHROME.search(_hint(x)) for x in c.iter() if isinstance(x.tag, str)):
        return False
    t = _rx23.sub(" ", "".join(c.itertext())).strip()
    if len(t) < 4 or len(t) > 1500 or COPYRIGHT.search(t) or _FOOT_LEGAL.search(t):
        return False
    return sum(len(_rx23.sub(" ", "".join(x.itertext())).strip()) for x in c.iter("a")) <= 0.55 * len(t)


def _content_header(c, parent, aside=False):
    if not (_on() or aside) or not hconv_html("hdrhead") or (parent.tag.lower() == "body" and not (aside or (hconv_html("hdrbody") and not _has_main(parent)))):
        return False
    if not any(True for _ in c.iter("h1", "h2", "h3", "h4", "h5", "h6")):
        if aside or not hconv_html("hdrplain") or not any(isinstance(a.tag, str) and a.tag.lower() in ("article", "section") for a in c.iterancestors()) or \
                any(True for _ in c.iter("a", "button", "input", "select", "form", "nav")) or _MENUISH.search(_hint(c)):
            return False
        t = "".join(c.itertext()).strip()
        return 2 <= len(t) <= 400 and any(ch.isalpha() for ch in t) and not _BOXLABEL.fullmatch(t)
    t, lk = _node_text_len(c)
    if t and lk > 0.6 * t:
        if not (hconv_html("arthead") and any(a.tag == "article" for a in c.iterancestors())):
            return False
    navs = list(c.iter("nav"))
    if navs and _on() and hconv_html("hdrnav"):
        nt = sum(_node_text_len(n)[0] for n in navs)
        hs = [h for h in c.iter("h1", "h2", "h3", "h4", "h5", "h6") if not any(a in navs for a in h.iterancestors())]
        return bool(hs) and nt <= 0.3 * max(1, t)
    return not navs


LOGO = _rx62


def preroot_heads(body, root_el, w):
    import copy
    rl = [int(h.tag[1]) for h in root_el.iter("h1", "h2", "h3", "h4", "h5", "h6")]
    if root_el is body or (rl and min(rl) <= 1):
        return []
    picks = []
    for x in body.iter():
        if x is root_el:
            break
        if not isinstance(x.tag, str) or not _rx41.fullmatch(x.tag.lower()) or _hidden(x):
            continue
        lvl = int(x.tag[1])
        if rl and lvl >= min(rl):
            continue
        txt = " ".join(x.itertext()).split()
        txt = " ".join(txt)
        if not (2 <= len(txt) <= 200):
            continue
        if sum(len(" ".join(a.itertext()).strip()) for a in x.iter("a")) >= 0.9 * len(txt):
            continue
        bad = False
        for a in [x] + list(x.iterancestors()):
            if not isinstance(a.tag, str):
                continue
            if a.tag.lower() in ("nav", "footer", "aside", "a", "form", "button", "ul", "ol", "li", "table", "dl") or _hidden(a):
                bad = True
                break
            hint = _hint(a)
            if LOGO.search(hint) or head_chrome(a) or (a.tag.lower() != "header" and _neg(hint) and not POS.search(hint) and "head" not in hint.lower() and "title" not in hint.lower() and "tit" not in hint.lower()):
                bad = True
                break
        if bad or any(txt == p[1] for p in picks):
            continue
        picks.append((x, txt))
    return [p[0] for p in picks[:3]]


def _chrome_blk(x):
    if not isinstance(x.tag, str):
        return True
    t = x.tag.lower()
    if t in DROP or t in CHROME or _hidden(x):
        return True
    hint = _hint(x)
    return head_chrome(x) or bool(LOGO.search(hint)) or bool(_neg(hint) and not POS.search(hint))


def _file_href(a):
    h = (a.get("href") or "").strip().split("#")[0].split("?")[0]
    return bool(FILE_LINK.search(h))


def _first_text_heading(x):
    for d in x.iter():
        if not isinstance(d.tag, str) or d.tag.lower() in ("style", "script", "noscript", "template"):
            continue
        if d.tag.lower() in ("h1", "h2", "h3", "h4", "h5", "h6"):
            tt = " ".join(d.itertext()).strip()
            return len(tt) >= 2 and sum(len(" ".join(a.itertext()).strip()) for a in d.iter("a")) < 0.5 * len(tt)
        if d is not x and (d.text or "").strip() and d.tag.lower() not in ("a",):
            return False
    return False


def _add_sibling_sections(root_el, body):
    par = root_el.getparent()
    if par is None or par is not body or root_el.tag.lower() not in ("section", "article", "div", "main"):
        return root_el
    root_t = max(1, _node_text_len(root_el)[0])
    take, tot = [], 0
    for s in root_el.itersiblings():
        if not isinstance(s.tag, str):
            continue
        if s.tag.lower() not in ("section", "article", "div") or _chrome_blk(s):
            break
        if s.tag != root_el.tag or set(s.attrib) != set(root_el.attrib):
            break
        t, lk = _node_text_len(s)
        if (t - lk) < 15 or lk > 0.5 * t or not _first_text_heading(s) or tot + t > root_t:
            break
        take.append(s)
        tot += t
    if not take:
        return root_el
    import copy
    from .. import trace as _tr
    _tr.fire("mainsib", " ".join(take[0].itertext())[:80])
    wrap = LH.Element("div")
    for x in [root_el] + take:
        c2 = copy.deepcopy(x)
        c2.tail = None
        wrap.append(c2)
    return wrap


def _expand_root(root_el, body):
    root_t = max(1, _node_text_len(root_el)[0])
    node = root_el
    took = 0
    added = []
    _kind = _on() and hconv_html("sectkind")
    if _kind:
        from .webctl import _own, of_one_kind
    for _ in range(2):
        par = node.getparent()
        if par is None or not isinstance(par.tag, str) or par.tag.lower() in ("body", "html") or par is body:
            break
        if _hc("htmlrootexpnt") and par.tag.lower() in ("table", "thead", "tbody", "tfoot", "tr", "td", "th", "caption", "colgroup"):
            break
        ph = _hint(par)
        if par.tag.lower() in CHROME or head_chrome(par) or (_neg(ph) and not POS.search(ph)):
            break
        keep = []
        for s in par:
            if s is node or not isinstance(s.tag, str):
                continue
            if _chrome_blk(s) and not (_kind and s.tag == "header" and _content_header(s, par) and _node_text_len(s)[0] >= 15):
                continue
            t, lk = _node_text_len(s)
            _st = " ".join(s.itertext()).split()
            _st = " ".join(_st)
            if _rx63.search(_hint(s)) or (len(_st) <= 160 and len(_rx64.findall(_st)) >= 2):
                continue
            links = [a for a in s.iter("a")]
            filelinks = bool(links) and all(FILE_LINK.search(" ".join(a.itertext()).strip()) or (_hc("htmlfilebtn") and _file_href(a)) for a in links if " ".join(a.itertext()).strip())
            if (t - lk) >= 15 and lk <= 0.5 * t or (filelinks and t >= 6) or _kind and lk < t and of_one_kind(s, root_el) and _own(s) >= 40 and _first_text_heading(s):
                if took + t > root_t:
                    continue
                keep.append(s)
                took += t
        if keep:
            added.extend(keep)
            for s in list(par):
                if s is node or s in keep or not isinstance(s.tag, str):
                    continue
                s.drop_tree()
            node = par
        else:
            break
    return node if added else root_el


def _head_word_only(hint):
    ws = [m.group(2).lower() for tok in hint.split() for m in NEG.finditer(" " + tok)]
    return bool(ws) and all(w in ("header", "head") for w in ws)


def _has_text_heading(x):
    for h in x.iter("h1", "h2", "h3", "h4", "h5", "h6"):
        tt = " ".join(h.itertext()).strip()
        if len(tt) >= 2 and sum(len(" ".join(a.itertext()).strip()) for a in h.iter("a")) < 0.9 * len(tt):
            return True
    return False


def _linkdens_keep(x, neg):
    return bool(os.environ.get("EXP_LD")) and _on()


_SURVEY = _re_hoist.compile(r"\uc774\s*(?:\ud398\uc774\uc9c0|\uc815\ubcf4|\uc790\ub8cc|\uae00).{0,30}(?:\ub9cc\uc871|\ub3c4\uc6c0)|(?:was|is) this (?:page|article|information|content)\s+(?:\w+\s+)?(?:helpful|useful)|did you find what you", 2)


def prune_nav(el):
    M = _subtree_raw(el)
    root_t = M[el][0]
    _code = {d: True for q in el.iter("pre") for d in q.iter()} if _on() and hconv_html("prefence") else {}
    _inl = _on() and hconv_html("inline")
    if _inl:
        from .webctl import in_line, keep_tail
    for x in list(el.iter("ul", "ol", "div", "nav", "p", "section", "span", "button", "a")):
        if x.getparent() is None or (x is el and _on()):
            continue
        if x in _code:
            continue
        _m = M.get(x)
        if _m is not None:
            t, lk = _m[0], min(_m[1], _m[0])
        else:
            t, lk = _node_text_len(x)
        hint = _hint(x)
        if t <= 200 and x.tag in ("div", "section", "p") and _on() and hconv_html("pagesurvey") and _SURVEY.search("".join(x.itertext())) and \
                x.find(".//input") is not None and x.find(".//h1") is None and x.find(".//table") is None:
            x.drop_tree()
            M = _subtree_raw(el)
            continue
        links = [a for a in x.iter("a")]
        avg = (sum(len(" ".join(a.itertext()).strip()) for a in links) / len(links)) if links else 0
        neg = _neg(hint) and not POS.search(hint) and not _STATE["soft"]
        if neg and _inl and in_line(x, hint):
            continue
        if neg and _on() and hconv_html("hdrkeep") and t > 0 and lk <= 0.5 * t and _head_word_only(hint) and _has_text_heading(x):
            neg = False
        if neg and _on() and hconv_html("hdrmeta") and t >= 15 and lk <= 0.5 * t and _head_word_only(hint) and \
                any(a.tag in ("article", "main") for a in x.iterancestors()) and not any(True for _ in x.iter("nav", "form", "input", "select")):
            neg = False
        if (neg or head_chrome(x)) and _plain_box(x, hint):
            continue
        if head_chrome(x) and x is not el and t <= 0.6 * max(1, root_t) and not _STATE["soft"]:
            neg = True
            t = 0
        if neg and _on() and hconv_html("relkeep") and _related_block(x, hint):
            neg = False
            t = _node_text_len(x)[0]
        if _STATE["soft"] and not neg and any(True for _ in x.iter("h1", "h2", "h3", "h4", "h5", "h6")):
            continue
        if neg and t < 400 or (t and lk / t > 0.75 and len(links) >= 3 and avg < 8 and not _linkdens_keep(x, neg)):
            if not neg and _hc("navfile") and any(FILE_LINK.search(" ".join(a.itertext()).strip()) for a in links):
                continue
            if not neg and _headed_list(x, links):
                continue
            _oh = None
            if _on() and lk > 0.5 * t and hconv_html("emptied"):
                from .webctl import orphan_title
                _oh = orphan_title(el, x)
            if _inl and x.tail and any(ch.isalnum() for ch in x.tail):
                _n = keep_tail(x)
                if _m is not None:
                    _m = [_m[0] - _n, _m[1]]
            if _m is not None:
                _anc = list(x.iterancestors())
                if any(isinstance(a.tag, str) and a.tag.lower() == "a" for a in _anc):
                    x.getparent().remove(x)
                    M = _subtree_raw(el)
                else:
                    for a in _anc:
                        pm = M.get(a)
                        if pm is None:
                            break
                        pm[0] -= _m[0]
                        pm[1] -= _m[1]
                    x.getparent().remove(x)
            else:
                x.getparent().remove(x)
            if _oh is not None and _oh.getparent() is not None:
                _oh.drop_tree()
                M = _subtree_raw(el)


def _related_block(x, hint):
    words = set()
    for tok in hint.split():
        for m in NEG.finditer(" " + tok):
            words.add(m.group(2).lower())
        for v in _rx60.split(tok):
            if HEAD_NEG.match(v):
                words.add(v.lower().rstrip("0123456789"))
    if words != {"related"}:
        return False
    for a in x.iterancestors():
        if isinstance(a.tag, str) and a.tag.lower() in ("aside", "nav", "footer"):
            return False
    if any(len(" ".join(p.text_content().split())) >= 100 for p in x.iter("p", "div") if not any(True for _ in p.iter("p", "div", "li", "ul")) or p.tag == "p"):
        return False
    if any(True for _ in x.iter("h2", "h3", "h4", "h5", "h6")):
        return True
    links = [" ".join(a.itertext()).strip() for a in x.iter("a")]
    links = [v for v in links if v]
    return len(links) >= 2 and sum(len(v) for v in links) / len(links) >= 12


COPYRIGHT = _rx65


def prune_tablenav(el):
    seen = 0
    for x in el.iter():
        if not isinstance(x.tag, str) or x is el:
            continue
        tg = x.tag.lower()
        if tg in ("h1", "h2", "h3", "h4", "h5", "h6", "ul", "ol", "dl", "pre", "blockquote") or (tg == "p" and len("".join(x.itertext()).strip()) > 40):
            return
        if tg != "table":
            continue
        if x.find(".//table") is not None:
            continue
        seen += 1
        if seen > 3:
            return
        links = [" ".join("".join(a.itertext()).split()) for a in x.iter("a")]
        links = [t for t in links if t]
        sep = r"[\s|/·>:,-]+"
        rest = len(re.sub(sep, "", "".join(x.itertext())))
        lk = sum(len(re.sub(sep, "", t)) for t in links)
        if len(links) >= 3 and len(x.findall(".//tr")) <= 2 and lk <= 12 * len(links) and rest - lk <= 40 and not any(FILE_LINK.search(t) for t in links) and \
                not any(True for _ in x.iter("th", "caption", "h1", "h2", "h3", "h4", "h5", "h6")):
            tail = x.tail
            par, prev = x.getparent(), x.getprevious()
            if tail and tail.strip():
                if prev is not None:
                    prev.tail = (prev.tail or "") + tail
                else:
                    par.text = (par.text or "") + tail
            par.remove(x)
            return


def prune_footer(el):
    total = len("".join(el.itertext()))
    if total > 400000:
        return
    items = [x for x in el.iter() if isinstance(x.tag, str) and x is not el and x.tag.lower() in ("p", "div", "span", "li", "address", "small", "td")]
    for x in reversed(items[-300:]):
        if x.getparent() is None or len(x) > 40:
            continue
        t = _rx23.sub(" ", "".join(x.itertext())).strip()
        if len(t) > 400 or not COPYRIGHT.search(t):
            continue
        if _on() and hconv_html("rightsline"):
            from .webctl import rights_line
            if not rights_line(x, t):
                continue
        best = x
        a = x.getparent()
        while a is not None and a is not el and a.tag.lower() not in ("body", "html", "main", "article"):
            ta = len(_rx23.sub(" ", "".join(a.itertext())).strip())
            if ta > 800 or any(True for _ in a.iter("h1", "h2", "h3", "table")):
                break
            best = a
            a = a.getparent()
        after = 0
        n = best
        while n is not None and n is not el:
            for sib in n.itersiblings():
                if isinstance(sib.tag, str):
                    after += len(_rx23.sub(" ", "".join(sib.itertext())).strip())
                    if _wh("tailend") and any(d.tag in ("h1", "h2", "h3", "h4", "h5", "h6", "table", "ul", "ol", "dl", "pre", "blockquote") for d in sib.iter() if isinstance(d.tag, str)):
                        after += 10 ** 6
                if sib.tail:
                    after += len(sib.tail.strip())
            n = n.getparent()
        if after <= 300 and total - len(t) >= 200:
            best.drop_tree()
            break


BRMARK = "\u2063BR\u2063"
_LINE_END = re.compile("[.!?\u2026\u3002\uff01\uff1f][\"')\\]\u201d\u2019\u300d\u300f\uff09]*$")
_LINE_LABEL = re.compile("^[^\\W\\d_][^:\uff1a.!?]{0,14}[:\uff1a](?:\\s|$)")
_LINE_ADDRESS = re.compile(r"(?:https?://|www\.|[\w.+-]+@[\w-]+\.)", re.I)
_LINE_RULE = re.compile(r"^[-=_]{2,}$")
_ENTRY_WIDTH = 60


def mail_lines(part):
    lines = [x.strip() for x in part.split(BRMARK)]
    lines = [x for x in lines if x]
    if len(lines) < 2:
        return "".join(lines)
    labels = [bool(_LINE_LABEL.match(x)) for x in lines]
    if sum(labels) < 2:
        labels = [False] * len(lines)
    ends = [bool(_LINE_END.search(x)) for x in lines]
    sentence, hit = [False] * len(lines), False
    for i in range(len(lines) - 1, -1, -1):
        hit = ends[i] or (hit and not (i + 1 < len(lines) and labels[i + 1]))
        sentence[i] = hit
    out = lines[0]
    for i in range(1, len(lines)):
        a, b = lines[i - 1], lines[i]
        if labels[i] or _LINE_RULE.match(b) or _LINE_RULE.match(a):
            sep = "\n"
        elif b[:1].islower() and not _LINE_ADDRESS.match(b):
            sep = " "
        elif ends[i - 1] or a.endswith((":", "\uff1a")):
            sep = "\n"
        elif sentence[i - 1] or len(a) + sum(unicodedata.east_asian_width(c) in "WF" for c in a) > _ENTRY_WIDTH:
            sep = " "
        else:
            sep = "\n"
        out += sep + b
    return out


def _hc_br():
    return _hc("htmlbr")


def _relhref(h):
    return not _rx66.match(h)


def _rootrel(h):
    return h.startswith("/") and not h.startswith("//")


_HCONV = []


def _hc(name):
    if not _HCONV:
        from ..structure import hconv
        _HCONV.append(hconv)
        globals()['_hc'] = __import__("functools").partial(hconv, None)
    return _HCONV[0](None, name)


def _rear_mark(sec):
    for x in sec.iter("ol", "ul"):
        x.set("data-atparser-rear", "1")
    return True


def _note_items(lst):
    lis = [x for x in lst if isinstance(x.tag, str) and x.tag.lower() == "li"]
    return bool(lis) and sum(1 for x in lis if _sem(x) & NOTE_BODY) * 2 >= len(lis)


_NAVW = _rx67


_DT_NUM = _rx68


def _kv_label(dt, txt):
    t = " ".join(txt.split())
    if _DT_NUM.match(t):
        return False
    n = 0
    for sb in dt.itersiblings():
        if not isinstance(sb.tag, str):
            continue
        if sb.tag.lower() == "dt":
            break
        if sb.tag.lower() == "dd":
            n += len(" ".join(" ".join(sb.itertext()).split()))
            if any(_file_href(a) or FILE_LINK.search(" ".join(a.itertext()).strip()) for a in sb.iter("a")):
                return False
    if t.endswith((":", "\uff1a")) and len(t) <= 40:
        return True
    if _wh("dtterm") and len(t) <= 40 and not t.endswith(("?", "\uff1f")):
        return True
    if _on() and hconv_html("dtlong") and not t.endswith(("?", "\uff1f")):
        from .webctl import long_term
        if long_term(dt, t):
            return True
    return len(t) <= 10 and n <= 120


_CRUMB_SEP = _rx69


def _crumb_like(h, lk, ht):
    from .. import trace as _tr
    rest = ht
    for x in lk:
        rest = rest.replace(x[0], "", 1)
    like = len(lk) >= 3 or bool(_CRUMB_SEP.search(rest)) or _in_nav(h)
    if not like:
        _tr.fire("crumbcard", ht[:80])
    return like


def _in_nav(el):
    for a in el.iterancestors():
        if not isinstance(a.tag, str) or a.tag.lower() in ("body", "html"):
            continue
        if a.tag.lower() in ("nav", "menu") or _NAVW.search(" ".join((a.get(k) or "") if k != "id" else _idword(a) for k in ("class", "id", "role", "aria-label"))):
            return True
    return False


def _own_lists(li):
    out = []
    for x in li.iter("ul", "ol"):
        if x is li:
            continue
        for a in x.iterancestors():
            if isinstance(a.tag, str) and a.tag.lower() in ("ul", "ol", "li", "table"):
                if a is li:
                    out.append(x)
                break
    return out


def _web():
    return bool(_STATE["on"] or _STATE.get("epub") or _STATE.get("webflat"))


def _wh(name):
    return _web() and hconv_html(name)


def hconv_html(name):
    return ("-html_" + name) not in os.environ.get("ATPARSER_HCONV", "")


def _toggle_label(b):
    if (b.get("type") or "").lower() in ("submit", "reset") or b.get("form") is not None:
        return False
    tid = (b.get("aria-controls") or b.get("data-bs-target") or b.get("data-target") or b.get("data-toggle-target") or "").strip().lstrip("#")
    if not tid or " " in tid:
        return False
    lab = " ".join(b.itertext()).strip()
    if sum(ch.isalpha() for ch in lab) < 4 or len(lab) > 200:
        return False
    root = b.getroottree().getroot()
    tg = root.xpath("//*[@id=$i]", i=tid)
    if _on() and hconv_html("shortanswer") and tg and tg[0] in _STATE["panels"] and tg[0] is not b and b not in tg[0].iterancestors():
        return True
    return bool(tg) and tg[0] is not b and b not in tg[0].iterancestors() and len(" ".join(tg[0].itertext()).strip()) > len(lab)


def _script_link_text(a):
    code = (a.get("href") or "") if (a.get("href") or "").strip().lower().startswith("javascript:") else (a.get("onclick") or "")
    if not _rx70.search(code):
        return False
    t = "".join(a.itertext())
    hang = sum("\uac00" <= c <= "\ud7a3" for c in t)
    lat = sum(c.isascii() and c.isalpha() for c in t)
    return hang >= 6 or (hang == 0 and lat >= 14) or hang + lat >= 14


RESP_CLS = _rx71
PAGER_CLS = _rx72


def prune_responsive(el):
    full = _rx23.sub("", "".join(el.itertext()))
    if len(full) > 400000:
        return
    for x in list(el.iter()):
        if not isinstance(x.tag, str) or x is el or x.getparent() is None:
            continue
        cls = x.get("class") or ""
        if PAGER_CLS.search(cls + " " + _idword(x)) and x.tag in ("ul", "ol", "div", "nav", "p", "span", "section"):
            if _node_text_len(x)[0] <= 200:
                x.drop_tree()
                full = _rx23.sub("", "".join(el.itertext()))
            continue
        if cls and RESP_CLS.search(cls):
            key = _rx23.sub("", "".join(x.itertext()))
            if len(key) >= 30 and full.count(key) >= 2:
                x.drop_tree()
                full = _rx23.sub("", "".join(el.itertext()))


def prune_controls(el):
    for a in list(el.iter("a")):
        href = (a.get("href") or "").strip().lower()
        if href.startswith("javascript:") or (a.get("onclick") and (not href or href.startswith("#"))):
            if _on() and hconv_html("jslink") and _script_link_text(a):
                continue
            if a.getparent() is not None:
                a.drop_tree()
    for x in list(el.iter("div", "ul", "ol", "span", "p")):
        if x is el or x.getparent() is None:
            continue
        btns = list(x.iter("button"))
        if len(btns) < 2 or any(True for _ in x.iter("h1", "h2", "h3", "h4", "h5", "h6", "table", "img")):
            continue
        if any((a.get("href") or "").strip() for a in x.iter("a")):
            continue
        inb_keep = [d for b in btns for d in b.iter()]
        inb = {id(d) for d in inb_keep}
        own = sum(len((d.text or "").strip()) for d in x.iter() if isinstance(d.tag, str) and id(d) not in inb)
        if own < 40:
            x.drop_tree()


_STATE = {"on": False, "soft": False}


def _on():
    return _STATE["on"] and _hc("mainwide")


def _dedupe_blocks(blocks, union=False):
    seen, drop = set(), []
    under, last = {}, None
    for i, b in enumerate(blocks):
        if b["t"] == "p":
            if b.get("outline"):
                last = i
            if not union or b.get("list") or b.get("pre") or b.get("role") not in (None, "paragraph"):
                continue
            key = _rx44.sub("", b.get("text", "")).lower()
            if len(key) < 4:
                continue
        elif b["t"] == "table":
            key = "T" + _rx44.sub("", "".join(
                "".join(k.get("text", "") for k in c.get("kids", []) if k.get("t") == "p") for r in b["rows"] for c in r)).lower()
            if len(key) < 31:
                continue
            under.setdefault(key, {})[i] = last
        else:
            continue
        if key in seen:
            drop.append(i)
        else:
            seen.add(key)
    if hconv_html("tabrepeat"):
        many = {i for v in under.values() if len(set(v.values())) >= 3 for i in v}
        drop = [i for i in drop if i not in many]
    for i in reversed(drop):
        del blocks[i]


def _style_text(root):
    out = []
    n = 0
    for st in root.iter("style"):
        t = st.text or ""
        if (st.get("media") or "all").lower() not in ("all", "screen", ""):
            continue
        t = _rx73.sub("", t)
        t = _rx74.sub("", t)
        n += len(t)
        if n > 600000:
            break
        out.append(t)
    return chr(10).join(out)


SOFT_MIN = 50


def _blocks_chars(blocks):
    n = 0
    for b in blocks:
        if b.get("role") in ("header", "footer"):
            continue
        if b.get("t") == "p":
            n += len(_rx23.sub("", b.get("text", "")))
        elif b.get("t") == "table":
            n += len(_rx23.sub("", repr(b.get("rows", ""))))
    return n


def read_html_text(text, select_main=True, flat=False, widen=False):
    old = _STATE["on"]
    _old_wf = _STATE.get("webflat")
    _STATE["on"] = bool(widen)
    _STATE["webflat"] = bool(flat)
    try:
        res = _read_html_text(text, select_main, flat, widen)
        if widen and not flat and select_main and hconv_html("soft") and _blocks_chars(res[0]) < SOFT_MIN:
            res2 = None
            if hconv_html("softfoot"):
                _STATE["soft"] = True
                _STATE["softfoot"] = True
                try:
                    res2 = _read_html_text(text, False, flat, widen)
                finally:
                    _STATE["soft"] = False
                    _STATE["softfoot"] = False
                if _blocks_chars(res2[0]) == 0:
                    res2 = None
            if res2 is None:
                _STATE["soft"] = True
                try:
                    res2 = _read_html_text(text, False, flat, widen)
                finally:
                    _STATE["soft"] = False
            if _blocks_chars(res2[0]) > _blocks_chars(res[0]):
                return res2
        return res
    finally:
        _STATE["on"] = old
        _STATE["webflat"] = _old_wf


def _fix_source(root):
    if hconv_html("tblhoist"):
        for t in list(root.iter("table")):
            for c in list(t):
                cand = [c] if c.tag == "table" else (list(c) if c.tag in ("thead", "tbody", "tfoot", "tr") else [])
                for k in cand:
                    if k.tag == "table" and k.getparent() is not None and k.getparent().tag != "td":
                        tail = k.tail
                        k.tail = None
                        t.addnext(k)
                        k.tail = tail
    if hconv_html("loosecell"):
        from .webctl import loose_cells
        loose_cells(root)
    if hconv_html("prefence"):
        from .webctl import divide_listings
        divide_listings(root)
    if hconv_html("looselist"):
        from .webctl import loose_lists
        loose_lists(root)
    if hconv_html("latesrc"):
        from .webctl import late_pictures, quotes
        late_pictures(root)
        quotes(root)
    if hconv_html("inlineicon"):
        from .webctl import inline_icons
        inline_icons(root)
    if hconv_html("brwrap"):
        from .webctl import divide_paragraphs, lift_breaks, title_lines
        lift_breaks(root)
        if hconv_html("boldline"):
            title_lines(root)
        divide_paragraphs(root)
    if hconv_html("labelgap"):
        from .webctl import label_gaps
        label_gaps(root)
    if hconv_html("legend"):
        for x in root.iter("legend"):
            x.tag = "p"
    if hconv_html("rotext"):
        for ta in list(root.iter("textarea")):
            if ta.get("readonly") is None and ta.get("disabled") is None:
                continue
            txt = ta.text or ""
            lines = [ln.strip() for ln in txt.splitlines() if ln.strip()]
            if len(_rx23.sub("", txt)) < 60 or len(lines) < 1:
                continue
            div = LH.Element("div")
            for ln in lines:
                p = etree.SubElement(div, "p")
                p.text = ln
            div.tail = ta.tail
            ta.getparent().replace(ta, div)


_CONTROL = re.compile(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f\ufffe\uffff]|&#0*(?:[1-8]|1[124-9]|2\d|3[01]|127|6553[45])(?!\d);?|&#x0*(?:[1-8bcef]|1[0-9a-f]|7f|fff[ef])(?![0-9a-f]);?", re.I)
_UNSEEN = re.compile(r"[\u00ad\u200b\u2060\ufeff]|&(?:shy|ZeroWidthSpace|NoBreak);|&#0*(?:173|8203|8288|65279)(?!\d);?|&#x0*(?:ad|200b|2060|feff)(?![0-9a-f]);?", re.I)


def _read_html_text(text, select_main=True, flat=False, widen=False):
    text = _rx75.sub("", text)
    if _on() and hconv_html("unseen"):
        text = _UNSEEN.sub("", text)
    text = _CONTROL.sub(" ", text)
    try:
        root = LH.document_fromstring(text)
    except (etree.ParserError, ValueError):
        root = LH.fromstring("<html><body><p>%s</p></body></html>" % text)
    if _wh("deeppage"):
        from .webctl import cut_short, read_shallow
        if cut_short(root):
            root = read_shallow(text)
    body = root.find("body")
    if body is None:
        body = root
    if hconv_html("postable"):
        postable.take(body)
    svgpic.take(body, _style_text(root))
    if hconv_html("countnum"):
        csscount.take(root, _style_text(root))
    if _on():
        _fix_source(root)
    base = None
    for xp in (".//base[@href]", ".//link[@rel='canonical']", ".//meta[@property='og:url']"):
        el = root.find(xp)
        if el is not None:
            base = el.get("href") or el.get("content")
            if base and base.startswith("http"):
                break
            base = None
    css = None
    if _on() and not flat and hconv_html("css"):
        css = parse_css(_style_text(root)) or {"*": {}}
    w = Walker(css, base=base, flat=flat)
    _STATE["hidsel"] = parse_hidden(_style_text(root)) if _wh("hidcss") else {}
    if not flat:
        w.cssind = parse_indents(_style_text(root))
    if _wh("edgedepth"):
        from .cssbox import Cascade
        w.cas = Cascade(_style_text(root))
    if _wh("listlabel"):
        from .listlabel import Labels
        w.labels = Labels(_style_text(root), root)
    if _on() and not flat and hconv_html("address"):
        from .webctl import section_addresses
        section_addresses(body)
    if _on() and not flat and hconv_html("tablabel"):
        from .webctl import tab_labels
        tab_labels(body, _MENUISH, HIDDEN_CLS)
    _STATE["panels"] = _toggled_panels(body) if _on() and not flat and hconv_html("togglepanel") else ()
    if _on() and not flat and hconv_html("spoken"):
        from .webctl import spoken_words
        spoken_words(body, _hidden)
    if _on() and not flat and hconv_html("rolehead"):
        from .webctl import declared_titles
        declared_titles(body)
    if _on() and not flat and hconv_html("headctl"):
        from .webctl import head_controls
        head_controls(body)
    if _on() and not flat and hconv_html("titlelink"):
        from .webctl import own_title
        own_title(root, body, _TC_SEP)
    if _on() and not flat and hconv_html("notemark"):
        from .webctl import note_marks
        note_marks(body)
    if _on() and not flat and hconv_html("prefence"):
        from .webctl import bare_listings, line_listings
        line_listings(body)
        bare_listings(body)
    if _on() and not flat and hconv_html("hdrtitle"):
        from .webctl import header_titles
        header_titles(body, _TC_SEP, lambda x: _neg(_hint(x)) and not POS.search(_hint(x)) and _head_word_only(_hint(x)))
    if _on() and not flat and hconv_html("selfmark"):
        from .webctl import self_marks
        self_marks(body)
    _trail = None
    if _on() and not flat and not _STATE["soft"] and hconv_html("twinbar"):
        from .webctl import Trail, twin_tables
        _trail = Trail(body)
        twin_tables(body, _trail)
    if _on() and not flat and hconv_html("landmark"):
        from .webctl import landmarks
        landmarks(body)
    main = body.find(".//main")
    union = False
    if main is not None and _on() and hconv_html("multimain"):
        mains = [m for m in body.iter("main") if not any(a.tag == "main" for a in m.iterancestors())]
        if len(mains) > 1:
            main = max(mains, key=lambda m: (lambda t: t[0] - t[1])(_node_text_len(m)))
            sig = lambda m: frozenset(t for t in ((m.getparent().get("class") or "").split() if m.getparent() is not None else []) if not _rx76.search(t))  # noqa: E731
            grp = [m for m in mains if sig(m) == sig(main) and sig(main)]
            if len(grp) > 1:
                import copy
                wrap = LH.Element("div")
                for m in grp:
                    wrap.append(copy.deepcopy(m))
                main = wrap
            elif hconv_html("mainunion"):
                tx = [(lambda t: t[0] - t[1])(_node_text_len(m)) for m in mains]
                if sum(tx) > 0 and max(tx) < 0.6 * sum(tx) and sum(1 for x in tx if x >= 0.1 * max(tx)) >= 3:
                    import copy
                    wrap = LH.Element("div")
                    for m in mains:
                        wrap.append(copy.deepcopy(m))
                    main = wrap
                    union = True
    if main is None:
        main = body.find(".//*[@role='main']")
    if main is None:
        arts = body.findall(".//article")
        main = arts[0] if len(arts) == 1 else None
    _mc = False
    if main is None and select_main:
        main = main_content(body)
        _mc = main is not None
    elif main is not None and select_main and widen and not flat and _hc("mainwide"):
        main = _widen_main(body, main)
    if _STATE["soft"]:
        main = None
    root_el = main if main is not None else body
    _noise = lambda x: _chrome_blk(x) or bool(_rx63.search(_hint(x)))  # noqa: E731
    _rights = lambda t: len(t) <= 800 and bool(COPYRIGHT.search(t) or _FOOT_LEGAL.search(t))  # noqa: E731
    if _mc and _on() and not flat and not _STATE["soft"] and hconv_html("celljoin") and root_el is not body:
        from .webctl import table_region
        root_el = table_region(root_el, body, w.cas, _noise, _rights)
    if _mc and _on() and not flat and not _STATE["soft"] and _hc("htmlrootexp"):
        root_el = _expand_root(root_el, body)
    if _mc and _on() and not flat and not _STATE["soft"] and hconv_html("rootwide") and root_el is not body:
        from .webctl import text_beside
        _r0, root_el = root_el, text_beside(root_el, body, _noise, _rights)
        _mc = root_el is _r0
    if _mc and _on() and not flat and not _STATE["soft"] and _hc("mainsib") and root_el is not body:
        root_el = _add_sibling_sections(root_el, body)
    prune_nav(root_el)
    if _on() and not flat and _wh("tablenav"):
        prune_tablenav(root_el)
    if _on():
        prune_footer(root_el)
    if hconv_html("controls"):
        prune_controls(root_el)
    if _on() and not flat and hconv_html("responsive"):
        prune_responsive(root_el)
    if _on() and not flat and not _STATE["soft"]:
        from . import webctl as _wc
        for _n, _f in (("noprint", _wc.prune_noprint), ("emptied", _wc.emptied_by_nav), ("smallform", _wc.prune_smallform), ("relbar", _wc.rel_bars), ("webtail", _wc.prune_tail)):
            if hconv_html(_n):
                _f(root_el)
        if hconv_html("toplink"):
            _wc.prune_toplinks(root_el, body)
    if _on() and hconv_html("prehead") and not flat and root_el is not body:
        ph = preroot_heads(body, root_el, w)
        if ph:
            import copy
            wrap = LH.Element("div")
            for h in ph:
                c2 = copy.deepcopy(h)
                c2.tail = None
                wrap.append(c2)
            w.walk(wrap)
    w.walk(root_el)
    if _on() and not flat and hconv_html("linkline"):
        from .webctl import links_over_lines
        links_over_lines(w.blocks)
    if _trail:
        from .webctl import twin_bars
        twin_bars(w.blocks, _trail)
    if _on() and not flat and hconv_html("dedupe"):
        _dedupe_blocks(w.blocks, union)
    if css is not None:
        for b in w.blocks:
            if b["t"] == "p" and b.get("outline"):
                _cs = css.get("h%d" % b["outline"], {})
                b["style"] = {"size": _cs.get("size") or 12.0 * {1: 2.0, 2: 1.5, 3: 1.17, 4: 1.0, 5: 0.83, 6: 0.67}[b["outline"]],
                              "bold": _cs.get("bold", True)}
            elif b["t"] == "p" and not (b.get("style") or {}).get("size") and b.get("role", "paragraph") == "paragraph":
                b["style"] = dict(b.get("style") or {}, size=12.0, bold=bool((b.get("style") or {}).get("bold")))
        if hconv_html("cellsize"):
            from .webctl import size_in_cells
            size_in_cells(w.blocks)
        seen = set()
        for b in w.blocks:
            if b["t"] != "p":
                continue
            key = _rx44.sub("", b.get("text", "")).lower()
            if not b.get("outline") and (b.get("style") or {}).get("bold") or (b.get("style") or {}).get("size", 12.0) > 12.5:
                lk = sum(len(x[0]) for x in (b.get("links") or []))
                if not b.get("outline") and ((key and key in seen) or (lk and lk >= 0.9 * len(b.get("text", "")))
                                             or _rx77.fullmatch(b.get("text", ""))):
                    b["style"] = {"size": 12.0, "bold": False}
            if key and b.get("outline"):
                seen.add(key)
    title = root.find(".//title")
    meta = {"title": title.text.strip() if title is not None and title.text else None, "author": None,
            "creation date": None, "modification date": None}
    if main is not None and hconv_html("chrome"):
        meta["page chrome"] = [b["text"] for b in w.chrome]
        return w.blocks, meta
    return w.chrome + w.blocks, meta


TITLE_SEP = _rx78


_H1_SRC = _rx79
_TC_SEP = _rx80


def _title_c(blocks, meta):
    t = " ".join((meta.get("title") or "").split())
    segs = [x.strip() for x in _TC_SEP.split(t) if x and x.strip()]
    if not segs:
        return
    key = lambda x: _rx81.sub("", x).lower()
    k = key(segs[0])
    if not k:
        return
    for b in blocks:
        if b.get("t") == "p" and (b.get("outline") or b.get("role") in ("heading", "title")) and b.get("role") not in ("header", "footer") \
                and key(b.get("text", "")) == k:
            b["outline"] = 1
            return


def _title_heading(blocks, meta):
    _hd = [b for b in blocks if b.get("t") == "p" and (b.get("outline") or b.get("role") in ("heading", "title"))]
    _t2 = False
    if _hd:
        if not (hconv_html("title2") and all((b.get("outline") or 0) >= 2 for b in _hd)):
            return
        _t2 = True
    if not any(b.get("t") in ("p", "table") and b.get("role") not in ("header", "footer") for b in blocks):
        return
    t = " ".join((meta.get("title") or "").split())
    if not t:
        return
    segs = [x.strip() for x in TITLE_SEP.split(t) if x and x.strip()]
    if not segs:
        return
    seg = (segs[0] if len(segs[0]) >= 4 else max(segs, key=len)) if _t2 else (max(segs, key=len) if len(segs) > 1 else segs[0])
    if _t2 and _rx82.search(t):
        return
    if _t2 and seg.strip().lower() in {b.get("text", "").strip().lower() for b in _hd}:
        return
    if _t2:
        if len(seg) < 2 or len(seg) > 160 or _rx83.fullmatch(seg):
            return
    elif len(seg) < 6 or len(seg) > 160 or _rx84.fullmatch(seg):
        return
    if not _rx85.search(seg) or _rx86.search(seg):
        return
    blocks.insert(0, {"t": "p", "text": seg, "role": "paragraph", "outline": 1, "style": {}})


def read(path):
    data = _fc.read(path)
    blocks, meta = read_html_text(decode(data), widen=True)
    from .webctl import lift_title, pictures_below_title
    if hconv_html("titlec") and not _H1_SRC.search(_rx87.sub("", data.decode("latin-1"))):
        _title_c(blocks, meta)
        if hconv_html("titletop"):
            lift_title(blocks, meta.get("title"), _TC_SEP)
        if hconv_html("titleline"):
            from .webctl import title_line
            title_line(blocks, meta.get("title"), _TC_SEP)
    elif hconv_html("titletop") and lift_title(blocks, meta.get("title"), _TC_SEP):
        pass
    elif hconv_html("title"):
        _title_heading(blocks, meta)
    if hconv_html("headfam"):
        from .webctl import section_lines
        section_lines(blocks)
    if hconv_html("toppic"):
        pictures_below_title(blocks)
    if hconv_html("signword"):
        from .webctl import sign_words
        sign_words(blocks)
    for b in blocks:
        b["page"] = 1
        b.pop("_face", None)
        b.pop("_term", None)
    return {"blocks": blocks, "meta": meta, "n_pages": 1, "page_wh": None, "comments": [], "warnings": []}

"""Adds context marks that say which document a passage belongs to."""
import os
import re
import sys
from html import unescape

from .slidectx import _CAPT, _DATE, _ISSUER, _PERSON, _URL, _content_line, _cut, _norm, _template, _tok, _words, comment_text

FMTS = ("docx", "doc", "odt", "rtf", "hwp", "hwpx", "pdf", "html", "htm", "xhtml", "epub", "md", "eml", "msg")
BUDGET = 34
N_ITEMS = 90


def _one(t):
    return " ".join(t.split()) if t else ""


def _pdf_items(kids, box=None):
    for k in kids or []:
        t = k.get("type")
        pg = k.get("page number") or 1
        if t in ("paragraph", "heading"):
            yield {"x": _one(k.get("content")), "h": (k.get("heading level") or 1) if t == "heading" else 0, "z": k.get("font size") or 0,
                   "bold": "bold" in (k.get("font") or "").lower(), "li": False, "p": pg, "box": box, "cell": None}
        elif t == "text block":
            yield from _pdf_items(k.get("kids"), box or ("b", k.get("id")))
        elif t == "list":
            for it in k.get("list items") or []:
                yield {"x": _one(it.get("content")), "h": 0, "z": it.get("font size") or 0, "bold": False, "li": True, "p": pg, "box": box, "cell": None}
        elif t == "table":
            for r, row in enumerate(k.get("rows") or []):
                for c, cell in enumerate(row.get("cells") or []):
                    for it in _pdf_items(cell.get("kids"), ("t", k.get("id"))):
                        it["cell"] = (r, c)
                        yield it


_ATT = re.compile(r"(?:\ucca8\ubd80|Attachment): ")


def _items(blocks, box=None, cell=None):
    for b in blocks or []:
        t = b.get("t")
        if t == "p":
            if b.get("role") in ("header", "footer", "comment", "footnote", "endnote") or b.get("_unseen") or b.get("pre"):
                continue
            s = b.get("style") or {}
            yield {"x": _one(b.get("text")), "h": (b.get("level") or 1) if b.get("role") == "heading" else 0, "z": s.get("size") or 0, "bold": bool(s.get("bold")),
                   "li": bool(b.get("list")), "lk": bool(b.get("links")) and sum(len(k[0] or "") for k in b["links"] if k) >= 0.6 * len(b.get("text") or ""),
                   "p": b.get("page", 1), "box": box, "cell": cell, "mh": bool(b.get("mail_head")) and b.get("outline") == 1, "mf": b.get("mail_header"),
                   "att": bool(b.get("mail_head")) and b.get("outline") == 2 and bool(_ATT.match(b.get("text") or ""))}
        elif t == "box":
            yield from _items(b.get("kids"), box or ("b", id(b)), cell)
        elif t == "table":
            for r, row in enumerate(b.get("rows") or []):
                for c, ce in enumerate(row):
                    if isinstance(ce, dict):
                        yield from _items(ce.get("kids"), ("t", id(b)), cell or (ce.get("r", r), ce.get("c", c)))


_NOWORD = re.compile(r"[\W_]+")


def _key(t):
    return _NOWORD.sub("", t).casefold()


_MAST = re.compile(r"(?:\uacf5\ub3d9|\ud569\ub3d9|\uc989\uc2dc|\uae34\uae09)?(?:\ubcf4\ub3c4|\ub3d9\uc815|\ucde8\uc7ac|\ube0c\ub9ac\ud551|\uae30\uc790\ub2e8|\uc5b8\ub860|\uc0ac\uc9c4|\ud589\uc0ac\uc0ac\uc9c4)(?:\ucc38\uace0|\uc124\uba85|\ud574\uba85|\ubc18\ubc15|\uc815\uc815)*\uc790\ub8cc(?:\ub9cc\ud654)?|\ubcf4\ub3c4\ucc38\uace0|"
                   r"(?:press|media|news)(?:release|story|statement|notice|room)?|forimmediaterelease|guidance|pressinformation|newsletter|"
                   r"memo(?:randum)?|notice|draft|(?:\uc815\ub840)?\ube0c\ub9ac\ud551|\ud64d\ubcf4\ubb3c|\ud604\uc7a5\uc0ac\uc9c4|\uad00\ub828\uc0ac\uc9c4|\uacf5\ubb38|\uacf5\uace0\ubb38?|\uc548\ub0b4\ubb38?|\uc591\uc2dd|\uc11c\uc2dd|\ub300\uc678\uc8fc\uc758|\ucd08\uc548")
_TOC = re.compile(r"(?:table\s*of\s*)?contents?\.?|index|cynnwys|\ubaa9\s*\ucc28|\ucc28\s*\ub840|inhalt(?:sverzeichnis)?|sommaire|\u76ee\u5f55|\u76ee\u6b21", re.I)
_SECTION = {w for w in ("abstract summary executivesummary introduction foreword forewords preface background overview purpose scope aims objectives keyfindings findings recommendations conclusion conclusions "
                        "notes note definitions glossary references bibliography appendix appendices annex annexes annexe attachment attachments enclosure enclosures acknowledgements acknowledgments "
                        "installation install usage licensing support contributing contact features quickstart gettingstarted license licence faq example examples changelog about documentation requirements "
                        "\uc11c\ub860 \uba38\ub9ac\ub9d0 \uac1c\uc694 \uc694\uc57d \ucd08\ub85d \ubc30\uacbd \ucd94\uc9c4\ubc30\uacbd \ubaa9\uc801 \uacb0\ub860 \ub4e4\uc5b4\uac00\uba70 \ub4e4\uc5b4\uac00\ub294\ub9d0 \ubd99\uc784 \ubcc4\ucca8 \ucc38\uace0 \ucc38\uace0\uc790\ub8cc \ubcc4\uc9c0 \ubcc4\ud45c \ucca8\ubd80 \ucca8\ubd80\ud30c\uc77c \ubd80\ub85d \uc77c\ub7ec\ub450\uae30 "
                        "\uc8fc\uc694\ub0b4\uc6a9 \ucd1d\uce59 \uc81c1\uc7a5\ucd1d\uce59 \uc624\ub298\uc758\ub9d0 \uacb0\uc7ac \ub2f4\ub2f9 \ud655\uc778").split()}
_NUMBERED = re.compile(r"\s*(?:\d{1,2}(?:\.\d{1,2})*[.)]\s|\d{1,2}(?:\.\d{1,2})+\s|[IVX]{1,5}\.\s|[\u2160-\u216b]|[\u2460-\u2473\u2776-\u277f]|\uc81c\s*\d+\s*[\uc7a5\uc808\uc870\uad00\ud3b8]|[\uac00-\ud558]\.\s|\(\d+\)\s|"
                       r"(?:chapter|section|part|article|appendix|annexe?|schedule|step|question|unit)\s+(?:\d+|[ivx]+|[a-z])\b\s*[:.\-\u2013]?\s*$|"
                       r"(?:chapter|section|article)\s+\d|[\u25a1\u25a0\u25cb\u25cf\u25c6\u25c7\u25b6\u25b7\u25aa\u25ab\u2610\u3147\u274d\u25c8\u203b\u2022*]|[<\u300a\u3010\u3008\u2039][^>]*[>\u300b\u3011\u3009\u203a]\s*$)", re.I)
_LATER = re.compile(r"(?:will|to) be (?:inserted|added|completed|confirmed)|\byour (?:proposed|project|name|organisation|organization)\b", re.I)
_ACT = re.compile(r"(?:the )?[^:]{3,80}\b(?:act|regulations|order) (?:19|20)\d\d(?: \(as amended\))?\.?", re.I)
_BARE = re.compile(r"(?:\ubd99\uc784|\ubcc4\ucca8|\ucc38\uace0|\ubcc4\uc9c0|\ubcc4\ud45c|\ucca8\ubd80|\ubd80\ub85d|\uc591\uc2dd|\uc11c\uc2dd)\s*(?:\uc81c?\s*\d+\s*\ud638?(?:\uc758\s*\d+)?|\d*)\s*(?:\uc11c\uc2dd)?")
_PHONE = re.compile(r"(?<!\d)(?:\+\d{1,3}[ \-]?)?\(?0?\d{1,4}\)?[ \-.\u2013)]\s?\d{3,4}[ \-.\u2013]\s?\d{3,4}(?!\d)|\u260e|\u2121|(?:\ub0b4\uc120|\uc804\ud654|\uc5f0\ub77d\ucc98)")
_RANKS = re.compile(r"(?:\uacfc\s*\uc7a5|\uad6d\s*\uc7a5|\ud300\s*\uc7a5|\uc2e4\s*\uc7a5|\ucc28\s*\uc7a5|\ubd80\s*\uc7a5|\uc0ac\s*\ubb34\s*\uad00|\uc8fc\s*\ubb34\s*\uad00|\uc11c\s*\uae30\s*\uad00|\uc5f0\uad6c\uad00|\uc5f0\uad6c\uc0ac|\ub2f4\ub2f9\uc790|\ucc45\uc784\uc790)")
_PRESS = re.compile(r"(?:\ubcf4\ub3c4|\uc0ac\uc6a9|\ucde8\uae09).{0,14}(?:\ubc14\ub78d\ub2c8\ub2e4|\uac00\ub2a5|\uc8fc\uc138\uc694|\uc8fc\uc2dc\uae30)|\ud6c4\s*\ubcf4\ub3c4|\uc870\uac04|\uc11d\uac04|\uc989\uc2dc|\uc5e0\ubc14\uace0|embargo|for immediate", re.I)
_HOLE = re.compile(r"_{3,}|\.{6,}|\u2026{3,}|\[(?:\s*|[^\]]{2,})\]|\(\(\w+\)\)|\{\{|<<|\b[Xx]{4,}\b")
_ORG = re.compile(r"(?:\uad00\uacc4\s*(?:\uae30\uad00|\ubd80\ucc98)\s*)?\ud569\s*\ub3d9|\((?:\uc0ac|\uc7ac|\uc8fc|\uc720)\)\s?\S+|\S+\s?\((?:\uc8fc|\uc720)\)|\u321c\s?\S+|(?:\uc0ac\ub2e8\ubc95\uc778|\uc7ac\ub2e8\ubc95\uc778|\uc8fc\uc2dd\ud68c\uc0ac)\s\S+|[\uac00-\ud7a3]{2,12}(?:\ubd80|\ucc98|\uccad|\uc704\uc6d0\ud68c|\ubcf8\ubd80|\uacf5\uc0ac|\uacf5\ub2e8|\uc13c\ud130|\ub300\ud559\uad50|\uc5f0\uad6c\uc6d0|\uc870\uc815\uc2e4|\ud611\ud68c|\uc7ac\ub2e8|\uc2dc\uccad|\ub3c4\uccad|\uad6c\uccad|\uad70\uccad)(?:\s\ub300\ubcc0\uc778(?:\uc2e4)?)?|"
                  r"(?:The )?(?:Department|Ministry|Office|Bureau|Agency|University|Council|Institute) (?:of|for)(?: (?:[A-Z][\w\u2019'\-]*,?|and|of|the|for|&))+|(?:[A-Z][\w\u2019'\-&.]*,? |of |the |and |for |& ){1,8}(?:University|Ministry|Council|Agency|Authority|Commission|Department|Ltd|Inc|LLC|GmbH|PLC|plc)\.?")
_POST = re.compile(r"\b[A-Z]{1,2}\d[\dA-Z]? ?\d[A-Z]{2}\b|\(?\d{5}\)?\s*[\uac00-\ud7a3]+(?:\uc2dc|\ub3c4)\s")
_LEGAL = re.compile(r"copyright|presented to parliament|command of (?:her|his) majesty|\u00a9|\(c\)|all rights reserved|\bisbn\b|\blicen[cs]ed?\b|\ubb34\ub2e8|\uc800\uc791\uad8c", re.I)
_SPACED = re.compile(r"(?:[\uac00-\ud7a3]\s+){1,}[\uac00-\ud7a3]")
_SENT = re.compile(r"(?:[.!?\u3002\u2026]|\ub2e4\.?)[\"'\u201d\u2019)\]]*\s*$")


def _tight(t):
    return t.replace(" ", "") if t[1:2] == " " and _SPACED.fullmatch(t) else t


_AUTHORS = re.compile(r"\s,?[a-d],[a-d]\b|[a-z]\d+,\d|^(?:[^\W\d_][\w.\u2019'\-]*\s+){1,4}[^\W\d_][\w\u2019'\-]*\s*[\u2217\u2020\u2021\u00a7\u00b6*]+$")


def _running(t, large=False):
    if large and len(t) <= 260 and t.rstrip()[-1:] not in ".\u3002":
        return False
    if len(t) > 160:
        return True
    e = t.rstrip("\"'\u201d\u2019)")
    return e[-1:] in tuple(".!?\u3002") and (len(t.split()) > 9 or e.endswith("\ub2e4."))


_SHORTENED = re.compile(r"\b(?:[A-Z]|co|corp|inc|ltd|dept|univ|et al|etc|jr|sr|st|no|vol|eds?)\.$", re.I)


def _says(t):
    e = t.rstrip("\"'\u201d\u2019)\u300d\u300f\uff09 ")
    return e[-1:] == "\u3002" or e[-1:] == "." and len(e.split()) > 5 and not _DATE.search(t) and not _SHORTENED.search(e)


def _dic(kind, s):
    return {w: kind for w in s.split()}


_LABEL = {**_dic("when", "\ubc30\ud3ec\uc77c\uc2dc \ubc30\ud3ec\uc77c \ubc30\ud3ec\uc77c\uc790 \ubc30\ud3ec\uc2dc\uc810 \ubc30\ud3ec \ubcf4\ub3c4\uc77c\uc2dc \ubcf4\ub3c4\uc2dc\uc810 \ubcf4\ub3c4\uc77c \uc81c\uacf5\uc77c \uc791\uc131\uc77c \uc791\uc131\uc77c\uc790 \ub4f1\ub85d\uc77c \uac8c\uc2dc\uc77c \uc2dc\ud589\uc77c \uc2dc\ud589\uc77c\uc790 \ubc1c\ud589\uc77c \ubc1c\uac04\uc77c \uacf5\uace0\uc77c \uc81c\uc815\uc77c \uac1c\uc815\uc77c \uc77c\uc790 \ub0a0\uc9dc \uc77c\uc2dc \ud68c\uc758\uc77c\uc2dc "
                         "\uac1c\ucd5c\uc77c\uc2dc \uae30\uc900\uc77c date dated published publicationdate dateofissue dateofpublication issuedate issued releasedate reportdate effectivedate validfrom dateofmeeting meetingdate "
                         "datepublished lastupdated updated posted postedon"),
          **_dic("who", "\ub2f4\ub2f9\ubd80\uc11c \ubd80\uc11c \ubd80\uc11c\uba85 \uc791\uc131\ubd80\uc11c \uc18c\uad00\ubd80\uc11c \uc8fc\uad00\ubd80\uc11c \ubc1c\uc2e0\ubd80\uc11c \uc791\uc131\uacfc \ubc1c\uc2e0 \ubc1c\uc2e0\uae30\uad00 \ubc1c\ud589 \ubc1c\ud589\ucc98 \ubc1c\ud589\uae30\uad00 \uae30\uad00\uba85 \uae30\uad00 \uc8fc\uad00 \uc8fc\ucd5c \uc218\uc694\uae30\uad00 \ubc1c\uc8fc\uae30\uad00 \uc2dc\ud589\uae30\uad00 \ub2f4\ub2f9\ubd80\ucc98 \uc791\uc131\uae30\uad00 \uc18c\uc18d \uc18c\uc18d\uae30\uad00 "
                         "\ub2f4\ub2f9\uacfc department division dept leaddepartmentoragency leaddepartment sponsoringdepartment issuedby issuer publisher publishedby organisation organization institution office unit from company"),
          **_dic("no", "\ubb38\uc11c\ubc88\ud638 \uad00\ub9ac\ubc88\ud638 \ubc1c\uac04\ubc88\ud638 \ub4f1\ub85d\ubc88\ud638 \uacf5\uace0\ubc88\ud638 \ubc1c\uac04\ub4f1\ub85d\ubc88\ud638 \uacfc\uc81c\ubc88\ud638 documentno documentnumber docno docref reference referenceno referencenumber refno ref reportno "
                        "reportnumber version versionno versionnumber revision rev issueno issue policyno contractno"),
          **_dic("name", "\uc81c\ubaa9 \ubb38\uc11c\uba85 \uac74\uba85 \uacfc\uc81c\uba85 \uc0ac\uc5c5\uba85 title subject documenttitle projecttitle coursetitle reporttitle re"),
          **_dic("other", "\ub2f4\ub2f9 \ub2f4\ub2f9\uc790 \ub2f4\ub2f9\uacfc\uc7a5 \ucc45\uc784\uc790 \uacfc\uc7a5 \ud300\uc7a5 \uc804\ud654 \uc5f0\ub77d\ucc98 \uc218\uc2e0 \uc218\uc2e0\uc790 \ucc38\uc870 \uacbd\uc720 \uc7a5\uc18c \ucc38\uc11d\uc790 \ucc38\uc11d \uc791\uc131\uc790 \uae30\ub85d \uc0ac\uc9c4 \ub9e4\uc218 \uc774\uba54\uc77c author authors contact contactperson phone tel email "
                           "to cc time place venue location room attendees present apologies status owner name address agegroup category stage signature signed page pages")}
_WHEN = re.compile(r"\s*(?:(?:\ud68c\uc758\s*|\uac1c\ucd5c\s*)?\uc77c\s*\uc2dc|\ubcf4\s*\ub3c4\s*(?:\uc77c\s*\uc2dc|\uc2dc\s*\uc810|\uc2dc\s*\uac01|\uc77c)|\ubc30\s*\ud3ec\s*(?:\uc77c\s*\uc2dc|\uc2dc\s*\uc810|\uc77c\s*\uc790?)?|\uc81c\uacf5\uc77c|\uc791\uc131\uc77c\uc790?|\ub4f1\ub85d\uc77c|\uac8c\uc2dc\uc77c|\uc2dc\ud589\uc77c\uc790?|\ubc1c\ud589\uc77c|\uacf5\uace0\uc77c|"
                   r"(?:first |last )?(?:published|updated|issued)(?: on| in)?|date of issue|report date|valid from|dated?)\s*[:\uff1a]?\s*(?=\S)", re.I)
_NO = re.compile(r"\s*(?:\ubb38\uc11c\s*\ubc88\ud638|\ubc1c\uac04\s*\ub4f1\ub85d\s*\ubc88\ud638|\uacf5\uace0\s*\ubc88\ud638|document no\.?|reference no\.?|report no\.?)\s*[:\uff1a]?\s*(?=\S)", re.I)
_MON = r"(?:jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?)"
_DAY = re.compile(r"(?:19|20)\d\d\s*\ub144\s*\d{1,2}\s*\uc6d4(?:\s*\d{1,2}\s*\uc77c)?|(?:19|20)\d\d\s*[.\-/]\s*(?:1[0-2]|0?[1-9])(?!\d)(?:\s*[.\-/]\s*\d{1,2}(?!\d))?\.?|[\u2019'\u2018`]\s?\d\d\s*\.\s*\d{1,2}\s*\.\s*\d{1,2}\.?|"
                  r"(?<![\d.])\d{1,2}(?:st|nd|rd|th)?\s+(?:of\s+)?" + _MON + r"\.?,?\s+(?:19|20)\d\d|" + _MON + r"\.?\s+\d{1,2}(?:st|nd|rd|th)?,?\s+(?:19|20)\d\d|" + _MON + r"\.?,?\s+(?:19|20)\d\d|"
                  r"\d{1,2}[./]\d{1,2}[./](?:19|20)?\d\d(?!\d)|\d{4}-\d\d-\d\d", re.I)


def _day(t):
    m = _DAY.search(t)
    return re.sub(r"\s+", " ", m.group(0)).strip() if m else ""


_COLON = re.compile(r"\s*[\u25a1\u25cb\u25c6\u25c7\u270d\u2756\u2022*\-]?\s*([^:\uff1a]{1,40}?)\s*[:\uff1a]\s*(.*)$")


def _field(t):
    m = _COLON.match(t)
    if m:
        k = _LABEL.get(_key(m.group(1)))
        if k:
            return k, m.group(2).strip()
        k = _key(m.group(1))
        if len(k) <= 34 and re.search(r"(?:number|referencenumber|approvalreference|\ubc88\ud638)$", k) and re.search(r"\d", m.group(2)) and len(m.group(2)) <= 30:
            return "no", m.group(2).strip()
    k = _LABEL.get(_key(t)) if len(t) <= 30 else None
    if k:
        return k, ""
    m = _WHEN.match(t)
    if m and len(t) <= 160 and _day(t):
        return "when", t[m.end():]
    m = _NO.match(t)
    if m and len(t) <= 60:
        return "no", t[m.end():]
    return None


def _org(t):
    t = _one(re.sub(r"[(\[<\u2039\u300a][^)\]>\u203a\u300b]*[)\]>\u203a\u300b]", " ", t))
    m = _RANKS.search(t)
    if m:
        t = t[:m.start()].strip(" ,/")
    t = _tight(t).strip(" ,/\u00b7:-")
    if not t or len(t) > 60 or _PHONE.search(t) or _PERSON.search(t) or _URL.search(t) or _template(t) or not any(c.isalpha() for c in t) or _LABEL.get(_key(t)) or re.search(r"(?:\uba85|\uc77c\uc2dc|\ubc88\ud638|\uad6c\ubd84)$", t):
        return ""
    return t


def _contact(blocks):
    for b in blocks or []:
        if b.get("t") == "box" and len(b.get("kids") or []) == 1:
            b = b["kids"][0]
        rows = b.get("rows")
        if not rows or len(rows) > 12 or b.get("t", b.get("type")) != "table":
            continue
        L = [x for x in (_items([b]) if "t" in b else _pdf_items([b])) if x["x"]]
        if len(L) > 1 and len(L) < 60 and L[0]["cell"] and _key("".join(x["x"] for x in L if x["cell"] == L[0]["cell"])).startswith("\ub2f4\ub2f9\ubd80\uc11c"):
            row = [x for x in L if x["cell"][0] == L[0]["cell"][0]]
            if any(re.match(r"\ucc45\uc784\uc790|\ub2f4\ub2f9\uc790", _key(x["x"])) for x in row):
                c = next((x["cell"][1] for x in row if x["cell"][1] > L[0]["cell"][1]), None)
                return _org(" ".join(x["x"] for x in row if x["cell"][1] == c))
    return ""


def _name(t):
    k = _key(t)
    if not k or _MAST.fullmatch(k) or _TOC.fullmatch(t.strip()) or k in _SECTION or _NUMBERED.match(t) or _BARE.fullmatch(t.strip()) or _template(t) or _PERSON.search(re.sub(r"^@[\w.\-]+/(?=[\w.\-]+$)", "", t)) or _PHONE.search(t) or _CAPT.match(t) and re.match(r"\W*[^\W\d]+\.?\s*[\d<\[(:]", t):
        return False
    if re.match(r"(?:note|nb|important|warning|attention|redacted|official)\b\s*(?:$|[:\-\u2013\u2014])|[&,;)]", t, re.I) or re.search(r"\bx{4,}\b", t, re.I):
        return False
    if "___" in t or re.search(r"\buse only\b", t, re.I) or re.fullmatch(r"\W*[^\W\d]+\W+(?:19|20)\d\d\W*", t) or re.match(r"(?:dear|hello|address of)\b|\uc548\ub155\ud558\uc138\uc694|\uc874\uacbd\ud558\ub294", t, re.I):
        return False
    if t.rstrip().endswith((":", "\uff1a")) and len(t.split()) <= 3 or not any(c.isalpha() for c in k) or _PRESS.search(t) and _DATE.search(t):
        return False
    d = re.sub(r"(?i)\b(?:revised|published|updated|(?:re-?)?issued|version|draft|final|date[ds]?|as|of|on|at|from|to)\b", "", _DAY.sub("", t))
    return len([c for c in d if c.isalpha()]) >= (2 if any(c > "\u2e7f" for c in d) else 3)


def _good(t):
    w = [x for x in _words(t) if any(c.isalpha() for c in x)]
    return len(w) >= 2 or bool(w) and len(w[0]) >= (3 if any(c > "\u2e7f" for c in w[0]) else 6)


_OPEN = re.compile(r"(?:\b(?:of|for|and|to|in|on|the|a|an|with|by|from|at|or|&)|[,:\-\u2013\u2014\u00b7\u2024\u2025\u2026]|\.\.)\s*$", re.I)
_CONT = re.compile(r"(?:of|for|and|to|in|on|with|from|at|or|&)\b", re.I)
_BY = re.compile(r"\s*(?:by|translated by|edited by|written by|author|authors)\b", re.I)


def _title(L, body, short=False):
    best, pick, nh, low, seen = 0, None, 0, 0, []
    press = any(_MAST.fullmatch(_key(x["x"])) for x in L[:12])
    for i, x in enumerate(L):
        t = x["x"]
        if _TOC.fullmatch(t.strip()) and not (x["cell"] and i < 3):
            break
        if x["h"]:
            nh += 1
        if _running(t, bool(body) and x["z"] >= 1.3 * body) and not x["h"] and not x["cell"]:
            nx = next((y for y in L[i + 1:] if y["h"]), None)
            if _PRESS.search(t) or pick is None and i <= 1 and nx is not None and nx["h"] == 1 and nx in L[i + 1:i + 3] and _name(nx["x"]) and sum(1 for y in L if y["h"] == 1) == 1:
                continue
            break
        if x["h"] and (_NUMBERED.match(t) or _key(t) in _SECTION):
            if pick is not None:
                break
            if re.fullmatch(r"(?:appendix|annexe?|attachment|enclosure|schedule)\s+[\dA-Z]{1,3}[.:]?", t.strip(), re.I):
                continue
            low = max(low, x["z"] or 1)
        big = body and x["z"] >= (1.5 if x["cell"] and not press else 1.2) * body or press and not x["cell"] and pick is None and x["z"] > body and not _day(t)
        if i and not x["h"] and not big:
            continue
        if x["li"] or not _name(t) or _AUTHORS.search(t) and len(t.split()) <= 12 or x.get("lab") or _ORG.fullmatch(t) or _ACT.fullmatch(t) or t.endswith((":", "\uff1a")) and not x["h"] or low and (x["z"] or 1) <= low:
            continue
        if not x["h"] and not big:
            nx = next((y for y in L[i + 1:] if y["x"]), None)
            if not (i == 0 and x["bold"] and not x["cell"] and nx is not None and not nx["bold"] and not nx["h"] and len(_words(t)) >= 3 and len(t) <= 150 and not _SENT.search(t)):
                continue
        if not _good(t) and not (short and x["h"] == 1 and nh == 1):
            continue
        s = (x["z"] or 12 * (1.6 - 0.1 * x["h"] if x["h"] else 1)) * (1.05 if x["bold"] else 1) * (1.2 if x["h"] == 1 else 1.05 if x["h"] else 1)
        if pick is not None and x["h"] and L[pick]["h"] and abs(L[pick]["z"] - x["z"]) <= 0.6 and _norm(t) in _norm(L[pick]["x"]):
            continue
        if s > best + 0.01:
            best, pick = s, i
        if not x["h"] or x["z"]:
            seen.append(i)
    if pick is not None and L[pick]["x"].isupper() and len(_words(L[pick]["x"])) <= 3:
        more = [i for i in seen if i != pick and i < pick and L[i]["z"] >= 0.65 * L[pick]["z"] and len(_words(L[i]["x"])) >= 4 and not _DATE.search(L[i]["x"]) and not _BY.match(L[i]["x"])
                and L[i]["z"] >= 1.25 * (body or 99) and not re.match(r"version|v\d", L[i]["x"], re.I)]
        if more:
            pick = max(more, key=lambda i: (L[i]["z"], -i))
    return pick


def _whole(L, k, body):
    a = b = k
    x = L[k]
    same = lambda y: abs(y["z"] - x["z"]) <= 0.6 and y["bold"] == x["bold"] and not y["li"] and not y.get("lab") and (y["cell"] is None) == (x["cell"] is None) and _name(y["x"]) and \
        not _NUMBERED.match(y["x"]) and y["x"][0] not in "-\u2013\u2014=~" and not _running(y["x"]) and not _DAY.fullmatch(y["x"].strip("() ")) and not _BY.match(y["x"])  # noqa: E731
    large = bool(body) and x["z"] >= 1.25 * body
    n = len(x["x"])
    while b + 1 < len(L) and b - k < 3 and same(L[b + 1]) and n + len(L[b + 1]["x"]) <= 170 and (large or _OPEN.search(L[b]["x"]) or _CONT.match(L[b + 1]["x"]) or L[b + 1]["x"][:1].islower()):
        b += 1
        n += len(L[b]["x"])
    while a > 0 and k - a < 2 and same(L[a - 1]) and n + len(L[a - 1]["x"]) <= 170 and (large or _OPEN.search(L[a - 1]["x"])):
        a -= 1
        n += len(L[a]["x"])
    return a, b


_BAR = re.compile(r"\s+[|\u2502]\s+")


def _lines(items):
    L = []
    for it in items:
        if it["x"]:
            it["x"] = _tight(it["x"])
            it["run"] = len(it["x"]) > 200
            L.append(it)
            if len(L) >= N_ITEMS:
                break
    for i, x in enumerate(L):
        if x.get("lab") or x["run"]:
            continue
        parts = _BAR.split(x["x"]) if "|" in x["x"] or "\u2502" in x["x"] else [x["x"]]
        f = [_field(p) for p in parts]
        if len(parts) > 1 and any(f):
            x["lab"] = [y for y in f if y]
            continue
        f = f[0] if len(parts) == 1 else None
        if f is None:
            continue
        if f[1] or f[0] == "other":
            x["lab"] = [f]
            continue
        val = []
        for y in L[i + 1:i + 5]:
            if x["cell"]:
                if y["box"] != x["box"] or not y["cell"] or y["cell"][0] != x["cell"][0]:
                    break
                c = y["cell"][1]
                if val and c != val[0][1]:
                    break
            elif y["cell"] or y["h"] or val and (f[0] != "who"):
                break
            if _field(y["x"]):
                if x["cell"] and y["cell"][1] == x["cell"][1] and not val:
                    continue
                break
            val.append((y, y["cell"][1] if x["cell"] else 0))
            if not x["cell"]:
                break
        v = " ".join(y["x"] for y, _ in val)
        if x["cell"] and val and val[0][1] != x["cell"][1]:
            row = [y for y in L[max(0, i - 12):i + 16] if y["cell"] and y["box"] == x["box"] and y["cell"][0] == x["cell"][0] and y["cell"][1] > val[0][1]]
            if f[0] == "name" and (x["cell"][1] or row or re.search(r"(?:\uba85|\uc77c\uc2dc|\ubc88\ud638|\uad6c\ubd84|\uae30\uad00|\uae08\uc561|\uc77c\uc790)$", v)):
                v = ""
        x["lab"] = [(f[0], v)]
        if v and (f[0] != "when" or _day(v)) and (f[0] != "name"):
            for y, _ in val:
                y.setdefault("lab", [])
        elif f[0] == "name" and v and _name(v) and _good(v) and len(v) <= 150:
            x["lab"] = [("name", v)]
    return L


def _split_label(L):
    i = 0
    while i + 1 < len(L):
        a, b = L[i], L[i + 1]
        if a["cell"] and a["cell"] == b["cell"] and a["box"] == b["box"] and len(a["x"]) <= 4 and len(b["x"]) <= 4 and _LABEL.get(_key(a["x"] + b["x"])):
            a["x"] += b["x"]
            del L[i + 1]
        else:
            i += 1


_SAYS = re.compile(r"\s*(?:\uc81c\s*\ubaa9|\uac74\s*\uba85|\ubb38\uc11c\uba85|(?:document |report )?title|subject|re)\b", re.I)
_PREFIX = re.compile(r"^\s*(?:(?:\ucc38\s*\uace0|\ubd99\s*\uc784|\ubcc4\s*\ucca8|\ucca8\s*\ubd80)\s*\d*(?=[\s\d.:)])[\s.:)]*|\ubcf4\ub3c4\s?\uc790\ub8cc\s*(?:\([^)]*\))?\s*[:\-]?\s+)|\s*\[[^\]]*\b(?:insert|your|name|enter)\b[^\]]*\]\s*", re.I)


def front(items, short=False, web=False):
    raw, text = [], 0
    for it in items:
        if it["x"]:
            raw.append(it)
            text += len(it["x"]) > 160 and not it["cell"]
            if len(raw) >= N_ITEMS or text > 4:
                break
    for x in raw[:12]:
        m = re.match(r"((?:\ubcf4\s*\ub3c4|\ub3d9\s*\uc815)\s*(?:\ucc38\s*\uace0|\uc124\s*\uba85|\ud574\s*\uba85)?\s*\uc790\s*\ub8cc)\s*(?=\S)", x["x"])
        if m and _ORG.fullmatch(_tight(x["x"][m.end():])):
            x["x"] = x["x"][m.end():]
    _split_label(raw)
    L = _lines(raw)
    if not L:
        return None
    w = {}
    for x in L:
        if x["z"] and not x["h"] and not x["cell"] or x["z"] and _running(x["x"]):
            w[x["z"]] = w.get(x["z"], 0) + len(x["x"])
    body = max(w, key=lambda z: (w[z], -z)) if w else 0
    k = _title(L, body, short)
    named, at = next(((v, x) for x in L[:40] for kd, v in x.get("lab") or [] if kd == "name" and v and _name(v) and _good(v) and len(v) <= 150), ("", None))
    if named and (_LATER.search(named) or _HOLE.search(named)):
        named = ""
    if named and k is not None and not at["cell"] and _SAYS.match(at["x"]) and L.index(at) < k and not _HOLE.search(named):
        k = None
    if k is None and not named:
        return None
    if k is None:
        k = next(i for i, x in enumerate(L) if any(kd == "name" and v == named for kd, v in x.get("lab") or []))
        a, b, title = k, k, named
    else:
        a, b = _whole(L, k, body)
        title = " ".join(x["x"] for x in L[a:b + 1])
        m = re.match(r"\s*(?:\uc81c\s*\ubaa9|\uac74\s*\uba85|subject|title|re)\s*[:\uff1a]\s*(?=\S)", title, re.I)
        title = title[m.end():] if m else title
        title = re.sub(r"[\s\-\u2013\u2014:(,]+$", "", _PREFIX.sub("", title)) or title if _PREFIX.search(title) else title
    rest = []

    def add(rank, i, t):
        t = re.sub(r"^[\s\-\u2013\u2014=~<>\u2039\u203a|,\u2756\u25cb\u25a1\u25aa\u2022]+|[\s\-\u2013\u2014=~<>\u2039\u203a|,]+$", "", t)
        q = _norm(t)
        if q and q not in _norm(title) and not (_norm(title) in q and 2 * len(_norm(title)) > len(q)) and not _HOLE.search(t) and not any(q in _norm(y[2]) for y in rest):
            rest[:] = [y for y in rest if _norm(y[2]) not in q or y[0] < rank or len(q) > 2 * len(_norm(y[2]))]
            rest.append((rank, i, t))
    if named and _norm(named) != _norm(title) and L[k]["cell"] and any(kd == "name" and v == named and x["box"] == L[k]["box"] for x in L for kd, v in x.get("lab") or []):
        add(1, k, title)
        title = named
    if named and _norm(named) not in _norm(title):
        add(0, L.index(at), named)
    heads = [x["x"] for x in L[:b + 1] if x["h"]]
    end = len(L)
    for i in range(b + 1, len(L)):
        if L[i]["h"] and not L[i].get("lab") and not _DAY.fullmatch(L[i]["x"].strip("() ")) or _TOC.fullmatch(L[i]["x"].strip()) or L[i]["p"] > L[b]["p"] + 1 or i > b + 30:
            end = i
            break
    when, who, big = {}, "", 0
    for i, x in enumerate(L[:end]):
        for kd, v in x.get("lab") or []:
            if kd == "when" and _day(v):
                when.setdefault("give" if re.match(r"\s*\ubc30\s*\ud3ec", x["x"]) else "any", (i, _day(re.split(r"\ubc30\s*\ud3ec\s*[:\uff1a]?", v)[-1]) or _day(v)))
            elif kd == "who" and _org(v) and not who:
                who = _org(v)
                add(1, i, who)
            elif kd == "no" and re.search(r"\d", v) and len(v) <= 40 and not _PHONE.search(v) and not _template(v):
                lab = re.match(r"\s*(version|revision|rev|issue|ref)", x["x"], re.I)
                add(1, i, ("%s %s" % (lab.group(1).capitalize(), v)) if lab and not re.search(r"[a-z]", v[:1], re.I) else v)
    d = when.get("give") or when.get("any")
    if d:
        add(0, d[0], d[1])
    nw = 0
    for i, x in enumerate(L[:a]):
        t = x["x"]
        if x.get("lab") or len(t) > 100 or t[:1] in "#*\u203b" or _MAST.fullmatch(_key(t)) or _PHONE.search(t) or _RANKS.search(t) or _URL.search(t) or _PRESS.search(t) or x["li"] or _running(t) or _says(t) or re.search(r"\s\uc774\ud6c4$|\ubcf4\ub3c4\uc790\ub8cc", t) or re.match(r"(?:note|address of)\b|official$", t, re.I) or t.count("\u2610") > 1 or _LATER.search(t):
            continue
        if _day(t) or _DATE.search(t) and re.fullmatch(r"[\W\d]*(?:\w+\W+)?(?:19|20)\d\d\W*", t):
            if not d:
                d = (i, _day(t) or t)
                add(0, i, d[1])
        elif body and x["z"] >= 1.25 * body and _name(t) and _good(t) and big < 2 and not (x["box"] and L[a]["box"] is None and _ORG.fullmatch(t)):
            big += 1
            add(1, i, t)
        elif _ISSUER.search(_org(t)) and len(t) <= 60 and (t[0] > "\u2e7f" or len(t.split()) > 1 and len(re.findall(r"\b[A-Z]", t)) > 1) and not (who and x["cell"]) and nw < 2:
            nw += 1
            add(1, i, _org(t))
        elif i == a - 1 and not x["cell"] and _content_line(t, title) and _name(t):
            add(2, i, t)
    for i in range(b + 1, len(L)):
        x = L[i]
        t = x["x"]
        if x.get("lab") or x.get("lk"):
            continue
        if x["cell"] and not (L[b]["cell"] == x["cell"] and L[b]["box"] == x["box"]) or _running(t) or _says(t) or _TOC.fullmatch(t.strip()) or x["p"] > L[b]["p"] or i - b > 12:
            break
        if re.match(r"[\uac00-\ud7a3] {1,3}[\uac00-\ud7a3](?=\s|$)", t):
            break
        nt = L[i + 1] if i + 1 < len(L) else None
        if x["h"]:
            nx = next((y for y in L[i + 1:] if y["h"]), None)
            if not (_DATE.search(t) and len(t) <= 60 and not _NUMBERED.match(t) and nt is not None and not _running(nt["x"]) and not nt["li"] and not nt["cell"] or _DAY.fullmatch(t.strip("() ")) or _BY.match(t) or nx is not None and x["z"] and nx["z"] and x["z"] >= 1.25 * nx["z"] and not _NUMBERED.match(t) and _key(t) not in _SECTION):
                break
            heads.append(t)
        if nt is not None and not x["h"] and not x["li"] and not re.match(r"\s*[-\u2013\u2014=(]", t) and (x["bold"] and not nt["bold"] or x["z"] >= 1.2 * (nt["z"] or 99)) and \
                (_running(nt["x"]) or _says(nt["x"]) or nt["li"]) and not _DATE.search(t) and not (i == b + 1 and x["z"] >= 1.2 * (nt["z"] or 99)):
            break
        if not x["li"] and i > b + 1 and L[i - 1]["li"] and L[i - 1]["box"] == x["box"] and not re.match(r"\s*[-\u2013\u2014=]", t) and not _DATE.search(t):
            continue
        if x["li"] and not re.match(r"\s*[-\u2013\u2014=]\s*\S", t) or _NUMBERED.match(t) and not _DATE.search(t):
            break
        if re.match(r"note\b", t, re.I) or _POST.search(t) or t.count("\u2610") > 1 or _LATER.search(t):
            continue
        if web and i > b + 1 and not _DATE.search(t):
            continue
        if sum(1 for c in t if c.isalpha()) < 0.5 * len(t.replace(" ", "")) and not _DATE.search(t) and not re.match(r"[A-Z]{2,}\b", t):
            continue
        if _PHONE.search(t) or _RANKS.search(t) and any(c > "\u2e7f" for c in t) or len(t) > 120 or not _content_line(t, title) or _key(t) in _SECTION or t[:1] in "#*\u203b" or _PRESS.search(t) or _LEGAL.search(t) or \
                re.search(r"[^\W\d]\s+\d{1,3}$", t) and not _DATE.search(t) or re.match(r"(?:dear|hello|address of)\b", t, re.I):
            continue
        if i == b + 1 and not x["li"] and body and x["z"] >= 1.25 * body and _good(t) and not _BY.match(t) and not _DATE.search(t):
            add(0, i, t)
            continue
        add((0 if not d and not any(r == 0 for r, _, _ in rest) else 1) if _DATE.search(_URL.sub("", t)) and len(t) <= 60 else 1 if _ISSUER.search(t) and len(t) <= 60 else 2 if not x["li"] else 3, i, t)
    return {"title": title, "rest": rest, "heads": heads, "who": who, "press": any(_MAST.fullmatch(_key(x["x"])) for x in L[:12])}


def _compose(title, rest, budget):
    title = _cut(title, budget)
    n, take = _tok(title), []
    for r, i, t in sorted(rest, key=lambda y: (y[0], y[1])):
        if _day(t) and len(_words(_DAY.sub("", t))) < 2 and any(_day(y) for _, y in take):
            continue
        if n + _tok(t) + 1 <= budget:
            take.append((i, t))
            n += _tok(t) + 1
    return " \u00b7 ".join([title] + [t for _, t in sorted(take)])


def _mail(its):
    sub = next((x["x"] for x in its if x.get("mh")), "")
    f = {}
    for x in its:
        if x.get("mf"):
            k, _, v = x["x"].partition(":")
            f.setdefault(_key(k), v.strip())
    c = front([x for x in its if not x.get("mh") and not x.get("mf")])
    sub = "" if re.fullmatch(r"\(.*\)", sub) else sub
    rest = []
    v = f.get("\ub0a0\uc9dc", "") or f.get("date", "")
    m = re.search(r"\d{1,2} [A-Z][a-z]{2} (?:19|20)\d\d|(?:19|20)\d\d-\d\d-\d\d", v)
    if m or _day(v):
        rest.append((2, 1001, m.group(0) if m else _day(v)))
    if not sub:
        return c and dict(c, rest=c["rest"] + rest)
    if c and (_norm(c["title"]) in _norm(sub) or _norm(sub) in _norm(c["title"])):
        return {"title": sub, "rest": c["rest"] + rest, "heads": [sub] + c["heads"]}
    return {"title": sub, "rest": rest, "heads": [sub]}


_SEP = re.compile(r"\s+[-|\u2013\u2014\u00b7\u00bb\u2022]+\s+|\s*::\s*")


def _property(c, meta, fmt, head):
    t, c = _one(meta.get("title")), c or {"title": "", "rest": [], "heads": []}
    if fmt == "md":
        rest = [(k, 500 + i, _day(v) or v if k == 0 else v) for i, (k, v) in enumerate(meta.get("front") or [])]
        if t and _name(t) and not meta.get("own"):
            c = {"title": t, "rest": [], "heads": [t]}
        return dict(c, rest=c["rest"] + [y for y in rest if _norm(y[2]) not in _norm(c["title"] + "".join(z[2] for z in c["rest"]))]) if c["title"] else None
    alone = False
    if fmt == "epub":
        from .structure import hconv
        alone = hconv(None, "bookname")
        c = dict(c, rest=[]) if alone else c
    if not t or not _name(t) or re.search(r"\.(?:docx?|html?|hwpx?|pdf|indd|epub)\b|_|^(?:untitled|unknown|index|home)\b", t, re.I):
        return c if c["title"] else None
    if alone:
        return dict(c, title=t)
    if fmt == "epub":
        who = _one(meta.get("author"))
        rest = [] if _norm(t) not in _norm(c["title"]) and _norm(c["title"]) not in _norm(t) else [y for y in c["rest"] if _content_line(y[2], t)]
        said = set(_words(t + " " + " ".join(y[2] for y in rest)))
        if who and not _PERSON.search(who) and len(who) <= 60 and not any(len(w) > 2 and w in said for w in _words(who)):
            rest = rest + [(2, 500, who)]
        return dict(c, title=t, rest=rest)
    parts = [p for p in _SEP.split(t) if p.strip()]
    site = parts[-1].strip() if len(parts) > 1 else ""
    own = t[:t.rfind(site)].rstrip(" -|\u2013\u2014\u00b7\u00bb\u2022:") if site else t
    h, p0 = _norm(c["title"]), _norm(parts[0])
    if h and h != p0 and h in p0 and len(p0) <= 2.5 * len(h) and h not in _norm(site):
        c = dict(c, title=parts[0].strip())
    elif h and (h == p0 or h in _norm(own) or len(parts) > 1 and p0 in h and len(p0) >= 4):
        pass
    elif len(p0) >= 2 and (len(parts) > 1 or _good(parts[0])) and _name(parts[0]) and p0 in _norm(head):
        c = {"title": parts[0].strip(), "rest": [], "heads": c["heads"]}
    else:
        return c if h else None
    if site and _norm(site) not in _norm(c["title"]) and len(site) <= 40 and not any(_norm(site) in _norm(y[2]) for y in c["rest"]):
        c = dict(c, rest=c["rest"] + [(1, 500, site)])
    return c


_YAML = re.compile(r"\ufeff?\s*(---|\+\+\+)[ \t]*\r?\n(.*?)\r?\n\1[ \t]*(?:\r?\n|$)", re.S)


def front_matter(src):
    m = _YAML.match(src)
    if not m:
        return {}
    f = {}
    for x in re.finditer(r"^([A-Za-z_\-\uac00-\ud7a3 ]{2,30})\s*[:=][ \t]*(\S.*)$", m.group(2), re.M):
        f.setdefault(_key(x.group(1)), x.group(2).strip().strip("\"'"))
    out = []
    for rank, keys in ((0, "date published updated \ub0a0\uc9dc \uc791\uc131\uc77c \uc77c\uc790"), (1, "organization organisation publisher department company \uae30\uad00 \ubd80\uc11c \ubc1c\ud589"), (1, "docno documentno number reference \ubb38\uc11c\ubc88\ud638"), (2, "author \uc791\uc131\uc790")):
        v = next((f[k] for k in keys.split() if f.get(k)), "")
        if v and len(v) <= 60 and v[0] not in "[{|>&*" and not _PERSON.search(v) and not _template(v) and (rank or _day(v)):
            out.append((rank, v))
    body = re.sub(r"^ {0,3}(```+|~~~+).*?^ {0,3}\1", "", src[m.end():], flags=re.M | re.S)
    return {"title": f.get("title", ""), "front": out, "own": bool(re.search(r"^# +\S|^\S.*\n=+[ \t]*$", body, re.M))}


def _clean(t):
    return _one(re.sub(r"\[\^[^\]]*\]|[\ue000-\uf8ff\U000f0000-\U0010ffff\u00ad\u200b-\u200f\u2060\ufeff\ufffc\ufffd]|\u00b6\s*$", "", t))


def of(path, fmt, blocks, meta=None, mode="cover"):
    try:
        if fmt == "md":
            from .fcache import read
            from .formats.html import decode
            meta = dict(meta or {}, **front_matter(decode(read(path))[:20000]))
        return mark(blocks, fmt, meta, mode=mode)
    except Exception as e:
        print("docmark skipped: %s: %s" % (type(e).__name__, str(e)[:100]), file=sys.stderr)
        return []


def mark(blocks, fmt="", meta=None, budget=BUDGET, mode="cover"):
    items = _pdf_items(blocks) if fmt == "pdf" else _items(blocks)
    say = lambda c: comment_text(_compose(_clean(c["title"]), [(r, i, _clean(t)) for r, i, t in c["rest"]] if mode != "title" else [], budget)) if c and c["title"] else ""  # noqa: E731
    if fmt in ("eml", "msg"):
        part, out = [("", [])], []
        for it in items:
            if it.get("att"):
                part.append((it["x"], []))
            elif it["x"]:
                part[-1][1].append(it)
        for at, its in part:
            if at:
                its = [dict(x, h=max(1, x["h"] - 2) if x["h"] else 0) for x in its[:N_ITEMS]]
            c = front(its) if at else _mail(its)
            out.append((at, say(c) or (out[0][1] if at else ""), c["heads"] if c else []))
        return out if any(t for _, t, _ in out) else []
    seen = []

    def tee():
        for it in items:
            seen.append(it["x"])
            yield it
    c = front(tee(), fmt == "md", fmt in ("md", "html", "htm", "xhtml"))
    if fmt in ("html", "htm", "xhtml", "epub", "md") and meta:
        c = _property(c, meta, fmt, "".join(seen)[:6000])
    if c and c.get("press") and not c["who"]:
        who = _contact(blocks)
        if who:
            c["rest"].append((1, 900, who))
    t = say(c)
    return [("", t, c["heads"])] if t else []


_DATA = re.compile(r"""(["'(])data:[^"')]{99,}""")


def _len(t):
    if "data:" in t:
        t = _DATA.sub(r"\1", t)
    if t.isascii():
        return len(t) / 3.5
    c = (len(t.encode("utf-8", "surrogatepass")) - len(t)) / 2
    return 0.65 * c + (len(t) - c) / 3.5


def _plain(t):
    return _norm(re.sub(r"\]\([^)]*\)|\[\^[^\]]*\]", "]", unescape(t)))


_HEAD = re.compile(r"^ {0,3}(?:#{1,6}[ \t]+(\S.*?)[ \t]*|((?:```|~~~).*))$", re.M)
_FENCE = re.compile(r"\s*(`{3,}|~{3,})(.*)")
_COMMENT = re.compile(r"^ {0,3}<!--(?:(?!-->)[^\n])*\n(?:(?!-->).)*-->", re.M | re.S)  # a comment over several lines
_FIGURE = re.compile(r"<figure\b[^<]*(?:<(?!/?figure\b)[^<]*)*</figure>", re.I)
_CODED = re.compile(r"`[^`]*`")
_TAG = re.compile(r"<[^>]*>")
_ITEM = re.compile(r"[-*+] ")
_LATE = re.compile(r"(?!1[.)])\d{1,9}[.)] |<footnote\b", re.I)
_TABLE = re.compile(r"<(?:table|figure|div|img)", re.I)
LONG = 450
EVERY = 300
SHORT = int(os.environ.get("ATPARSER_MARK_SHORT", "0"))


def _fence(line, now):
    m = _FENCE.match(line)
    if now:
        return "" if m and m.group(1).startswith(now) and not m.group(2).strip() else now
    return m.group(1) if m and (m.group(1)[0] == "~" or "`" not in m.group(2)) else ""


def _again(parts, every):
    out, run, table, above, fence = [], 0, 0, "", ""
    for k, at, text in parts:
        prev = True
        for x in text.split("\n"):
            if not x or x.isspace():
                prev = True
            else:
                html, f = "<" in x, x.lstrip()[:3]
                if run >= every and not table and not fence and x[0] not in " \t|>" and not _LATE.match(x) and not (x[0] == "<" and len(above) <= 80 and _TABLE.match(x)):
                    item = _ITEM.match(x)
                    if prev and not (item and above.rstrip().endswith((":", "\uff1a"))) or item and (above[0] == " " or _ITEM.match(above)):
                        out.append((k, at, not prev))
                        run = 0
                if fence == "<!--":
                    fence = "" if "-->" in x else fence
                elif not fence and f == "<!-" and x.lstrip().startswith("<!--") and "-->" not in x:
                    fence = "<!--"
                elif f in ("```", "~~~") and fence != "$$":
                    fence = _fence(x, fence)
                elif f[:2] == "$$" and x.count("$$") == 1 and fence in ("", "$$"):
                    fence = "" if fence else "$$"
                elif html and not fence:
                    low = _CODED.sub("", x.lower()) if "`" in x else x.lower()
                    table = max(0, table + low.count("<table") - low.count("</table") + low.count("<figure") - low.count("</figure"))
                run += _len(x)
                prev, above = False, x
            at += len(x) + 1
    return out


def _tables(m):
    out, depth, at = [], 0, 0
    m = _CODED.sub(lambda c: " " * len(c[0]), m) if "`" in m else m
    for t in re.finditer(r"</?table\b", m, re.I):
        if t[0][1] != "/":
            depth, at = depth + 1, at if depth else t.start()
        elif depth:
            depth -= 1
            if not depth:
                out.append((at, t.end()))
    return out


def _is_short(sec):
    n = 0
    for _, _, x in sec:
        for line in x.split("\n"):
            n += sum(map(str.isalnum, _TAG.sub("", line)))
            if n >= SHORT:
                return False
    return True


def _new(text, above):
    told = lambda k: any(h and (h == k or len(h) > 8 and (h in k or k in h)) for h in above)  # noqa: E731
    parts = text.split(" \u00b7 ")
    return " \u00b7 ".join(x for x in parts if not told(_norm(x))) if told(_norm(parts[0])) else text


def put(page_mds, parts, long=LONG, every=EVERY):
    if not parts:
        return page_mds
    todo = list(parts)
    text, skip, opening = "", set(), True
    shown = "<!-- document: %s -->"

    def start(p):
        return p[1], {_plain(h) for h in p[2]}, True
    if not todo[0][0]:
        text, skip, opening = start(todo.pop(0))
    first = text
    T = [m or "" for _, m in page_mds]
    heads, fence, path = [(-1, 0, 0, "", 0)], "", []
    for k, m in enumerate(T):
        figures = [x.span() for x in _FIGURE.finditer(m)] + _tables(m) if "<figure" in m else []
        if "<!--" in m:
            figures += [x.span() for x in _COMMENT.finditer(m)]
        for h in _HEAD.finditer(m) if "#" in m or "```" in m or "~~~" in m else ():
            if figures and any(a < h.start() < b for a, b in figures):
                continue
            if h.group(2):
                fence = _fence(h.group(2), fence)
            elif not fence:
                heads.append((k, h.start(), h.end(), h.group(1), len(h[0].split()[0])))
    add = {}
    n = len(T)
    for (k, _, e, t, lv), (k2, s2, _, _, _) in zip(heads, heads[1:] + [(n, 0, 0, "", 0)]):
        own, mine = False, k >= 0
        if mine:
            q = _plain(t)
            path = [x for x in path if x[0] < lv] + [(lv, q)]
            if todo and q == _plain(todo[0][0]):
                own, text = True, first
            elif opening and q in skip:
                mine = False
            else:
                opening = False
        if text:
            sec = [(k, e, T[k][e:s2])] if k == k2 else ([(k, e, T[k][e:])] if k >= 0 else []) + [(i, 0, T[i]) for i in range(k + 1, k2)] + ([(k2, 0, T[k2][:s2])] if k2 < n and s2 else [])
            if any(x and not x.isspace() for _, _, x in sec):
                here = mine and (_new(text, [x for _, x in path]) if _is_short(sec) else text)
                if here:
                    y = T[k][e + 1:T[k].find("\n", e + 1) + 1 or None]
                    add.setdefault(k, []).append((e, "\n\n" + shown % here + ("\n" if y and not y.isspace() else "")))
                if every and sum(_len(x) for _, _, x in sec) > long:
                    for i, at, tight in _again(sec, every):
                        add.setdefault(i, []).append((at, shown % text + ("\n" if tight else "\n\n")))
        if own:
            text, skip, opening = start(todo.pop(0))
    if not add:
        return page_mds
    out = []
    for k, (p, m) in enumerate(page_mds):
        if k in add:
            z, at = [], 0
            for i, x in add[k]:
                z += [m[at:i], x]
                at = i
            m = "".join(z) + m[at:]
        out.append((p, m))
    return out


_PAGE = re.compile(r"^(<!-- page \d+ -->(?:\n|$))", re.M)


def put_text(md, page_md, parts):
    if not parts:
        return md, page_md
    y = _PAGE.split(page_md or "")
    y[::2] = [t for _, t in put(list(enumerate(y[::2])), parts)]
    return put([(1, md)], parts)[0][1], "".join(y)

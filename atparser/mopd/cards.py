"""Handles the lettering of infographics."""
import os
import re

from . import core, lettering

ON = os.environ.get("ATPARSER_PIC_CARDS", "1")
_KIND = re.compile(r'\bdata-type="infographic"', re.I)
_TABLE = re.compile(r"<table\b.*?</table\s*>", re.I | re.S)
_CELL = re.compile(r"<t[dh]\b[^>]*>(.*?)</t[dh]\s*>", re.I | re.S)
_BLANK = re.compile(r"(<table\b[^>]*>\s*)<tr\b[^>]*>(?:\s*<t[dh]\b[^>]*>\s*</t[dh]\s*>)+\s*</tr\s*>\s*(?=<tr\b)", re.I)
_LETTERS = re.compile(r"<picture_text\b[^>]*>(.*?)</picture_text\s*>", re.I | re.S)

NAMES = os.environ.get("ATPARSER_PIC_CHART_NAMES", "1")
ALONE = os.environ.get("ATPARSER_PIC_CARDS_ALONE", "1")
_CHART = re.compile(r'\bdata-type="(?:bar_chart|stacked_bar_chart|line_chart|pie_chart|box_plot|scatter_plot|chart)"', re.I)


def named(tag):
    table = _TABLE.search(tag)
    end = tag.rfind("</picture_description>")
    if not table or end < 0 or not _CHART.search(tag[:tag.find(">")]):
        return tag
    rows = [_CELL.findall(row) for row in core._ROW.findall(table[0])]
    names = [name for row in rows[1:] if row and (name := " ".join(core._TAG.sub(" ", row[0]).split()))]
    return tag[:end] + f" It compares {', '.join(names)}." + tag[end:] if names else tag


def words(tag):
    tables = _TABLE.findall(tag)
    if not tables or not _KIND.search(tag[:tag.find(">")]) or not lettering.whole(tag):
        return tag
    letters = _LETTERS.search(tag)
    if letters and letters.start() > tag.find(tables[0]) >= 0 and "<table" in letters[1].lower():
        return tag
    known = {line.strip() for line in letters[1].splitlines()} if letters else set()
    cells = (" ".join(core._TAG.sub(" ", cell).split()) for table in tables for cell in _CELL.findall(table))
    new = [cell for cell in cells if cell and cell not in known]
    if new and letters:
        tag = tag[:letters.end(1)].rstrip() + "\n" + "\n".join(new) + tag[letters.end(1):]
    elif new:
        at = tag.index(tables[0])
        tag = tag[:at] + "<picture_text>" + "\n".join(new) + "</picture_text>\n" + tag[at:]
    return _BLANK.sub(r"\1", tag)


def pages(pages, mode="page_hybrid"):
    if mode != "page_hybrid" and ALONE != "1":
        return pages
    if ON == "1":
        pages = [core._FIG.sub(lambda m: words(m[0]), page) for page in pages]
    return [core._FIG.sub(lambda m: named(m[0]), page) for page in pages] if NAMES == "1" else pages

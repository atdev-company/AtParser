"""Recovers list levels on pages that are only pictures."""
import os
import re

_ON = os.environ.get("ATPARSER_LIST_LEVELS", "1") != "0"
_BULLET = "-*•◦▪▫○●◆◇■□▶►‣∙·–—"
_ITEM = re.compile(rf"([{re.escape(_BULLET)}]|\(?(?:\d{{1,3}}|[ivxIVX]{{1,5}}|[a-zA-Z]|[가-힣])[.)]|[①-⑳]|[㉠-㉭]|[一二三四五六七八九十]{{1,3}}、)\s+(?=\S)")
_FIRST = {"1", "a", "A", "i", "I", "가", "ㄱ", "①", "㉠", "一"}
_ALIKE = str.maketrans("·∙–—○▫", "••--◦□")
_SYLLABLES = "가나다라마바사아자차카타파하"


def _mark(mark, above):
    if mark in _BULLET:
        return ("bullet", mark.translate(_ALIKE)), None
    if len(mark) == 1:
        return ("round" if "①" <= mark <= "⑳" else "syllable round", ""), mark
    value = mark.strip("().、")
    form = re.sub(re.escape(value), "_", mark, count=1)
    if value.isdigit():
        return ("number", form), value
    if "가" <= value <= "힣":
        return (("syllable", form), value) if value in _SYLLABLES else (None, None)
    if mark.endswith("、"):
        return ("numeral", form), value
    case = "small" if value.islower() else "large"
    before = next((last for kind, last in reversed(above) if kind == (case, form)), None)
    if len(value) > 1 or value in "ivxIVX" and not (before and ord(before) + 1 == ord(value)):
        return (case + " roman", form), value
    return (case, form), value


def _run(lines):
    out, open_, gap = [], [], False
    for line in lines:
        if not line.strip():
            out.append(line)
            gap = True
            continue
        m = _ITEM.match(line)
        if not m:
            out.append("  " * (len(open_) - 1) + line)
            continue
        kind, value = _mark(m[1], open_)
        if kind is None:
            return list(lines)
        at = next((k for k in range(len(open_) - 1, -1, -1) if open_[k][0] == kind), None)
        if at is None:
            if open_ and (gap or value is not None and value not in _FIRST):
                open_ = []
            open_.append((kind, value))
        else:
            open_[at:] = [(kind, value)]
        gap = False
        text = ("- " + line[m.end():]) if kind[0] == "bullet" else line
        out.append("  " * (len(open_) - 1) + text)
    return out


_OTHER = re.compile(r"(?:^|(?<=\n))[ \t]*(?:(`{3,}|~{3,}).*?(?:\n[ \t]*\1|\Z)|\$\$.*?(?:\$\$|\Z)|<(figure|table)\b.*?(?:</\2\s*>|\Z))", re.S | re.I)


def page(text):
    if not _ON:
        return text
    out, at = [], 0
    for m in _OTHER.finditer(text):
        out += [_lists(text[at:m.start()]), m[0]]
        at = m.end()
    return "".join(out) + _lists(text[at:])


def _lists(text):
    result, run = [], []

    def close():
        tail = []
        while run and not _ITEM.match(run[-1]):
            tail.insert(0, run.pop())
        result.extend(_run(run) + tail)
        run.clear()
    for line in text.split("\n"):
        if _ITEM.match(line) or run and not line.strip():
            run.append(line)
        elif run and run[-1].strip() and not re.match(r"\s|#{1,6} |<|\|", line):
            run.append(line)
        else:
            close()
            result.append(line)
    close()
    return "\n".join(result)

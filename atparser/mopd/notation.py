"""Accepts readings whose only faults are notation."""
import re

from . import marks

_NUMBER = re.compile(r"<page_number>([^<>]*)</page_number>", re.I)
HARMLESS = re.compile(r"page_number_not_numeric|legacy_checkbox_glyph|bad_data_type:\w+")


def _running_line(m):
    text = m[1].strip()
    return f"<page_footer>{text}</page_footer>" if any(c.isalpha() for c in text) else m[0]


def repair(result):
    faults, raw = result.get("violations") or [], marks.inert(marks.clean(result["raw"]))
    if all(HARMLESS.fullmatch(str(v)) for v in faults) and result.get("finish", "stop") in ("stop", "stop_rescued"):
        whole = marks.restore(raw)
        raw = _NUMBER.sub(_running_line, whole) if faults and whole else raw if whole is None else whole
        if faults or raw != result["raw"]:
            return dict(result, raw=raw, violations=[], notation=list(faults) or ["marks"], guessed=marks.type_guessed(result["raw"], raw))
    return result if raw == result["raw"] else dict(result, raw=raw)


class Reader:
    def __init__(self, reader):
        self._reader = reader
        self.batch_size = reader.batch_size

    def read(self, images):
        return [repair(r) for r in self._reader.read(images)]

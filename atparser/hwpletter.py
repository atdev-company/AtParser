"""Takes the subject of an official letter as the document title."""
import re

from .trace import fire

ADDRESSEE = re.compile(r"\s*\uc218\s*\uc2e0\s*(?:\uc790|\ucc98)?\s*(?:[:\uff1a]\s*|\s+)\S")
SUBJECT = re.compile(r"\s*\uc81c\s*\ubaa9\s*(?:[:\uff1a]\s*|\s+)\S")
_END = re.compile(r"\ub05d\s*\.\s*$")
_APPROVAL = re.compile(r"\W{0,2}\s*(?:\uae30\uc548\uc790|\uae30\uc548\ucc45\uc784\uc790|\uac80\ud1a0\uc790|\uacb0\uc7ac\uc790|\ud611\uc870\uc790)(?:\s|$)|\s*\uc2dc\s*\ud589\s+\S.*-\s*\d+")


def _text(b):
    return " ".join((b.get("text") or "").split())


def mark(lines):
    a = next((i for i, (b, _, tab) in enumerate(lines[:12]) if not tab and ADDRESSEE.match(b["text"])), None)
    if a is None:
        return
    s = next((i for i in range(a + 1, min(a + 5, len(lines))) if not lines[i][2] and SUBJECT.match(lines[i][0]["text"])), None)
    if s is None or len(_text(lines[s][0])) > 200:
        return
    lines[s][0]["_tabtitle"] = lines[s][0]["_subject"] = True
    fire("s-hwpsubject", _text(lines[s][0])[:80])
    names = [b for b, _, tab in lines[:a] if not tab]
    ok = next((i for i in range(s + 1, len(lines)) if _APPROVAL.match(lines[i][0]["text"])), len(lines))
    end = next((i for i in range(ok - 1, s, -1) if _END.search(lines[i][0]["text"])), None)
    if end is not None:
        names += [b for b, _, tab in lines[end + 1:ok][:4 if ok < len(lines) else 1] if not tab and len(_text(b)) <= 40]
    elif ok < len(lines):
        names += [b for b, _, tab in lines[ok - 1:ok] if not tab and len(_text(b)) <= 40]
    for b in names:
        b["_cover"] = b["_office"] = True
        fire("s-hwpoffice", _text(b)[:80])

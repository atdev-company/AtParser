"""Conservative structural repair of model readings."""
import re

from .core import blocks, kind

_CONFIG = re.compile(
    r"(?m)^(?P<name>[\w.-]+\.(?P<ext>ini|toml|cfg|properties))\s*\n"
    r"(?P<body>(?:^[ \t]*[\w.-]+[ \t]*=[ \t]*[^\n<>]+(?:\n|$))+)\Z", re.I
)
_TYPE = re.compile(r'data-type="(?:infographic|natural_image|screenshot_from_computer)"', re.I)
_PRINT = re.compile(r"<picture_text>(.*?)</picture_text>", re.S)
_FENCE = chr(96) * 3


def _split_config(block):
    if kind(block) != "figure" or not _TYPE.search(block) or "<table" in block:
        return block
    printed = _PRINT.search(block)
    if not printed:
        return block
    snippet = _CONFIG.search(printed[1].rstrip())
    if not snippet or _FENCE in snippet[0]:
        return block
    label = printed[1][:snippet.start()].rstrip()
    if len(label.splitlines()) < 3:
        return block
    body = block[:printed.start(1)] + label + block[printed.end(1):]
    body = _TYPE.sub('data-type="screenshot_from_computer"', body, count=1)
    lang = snippet["ext"].lower()
    return f"{body}\n\n{snippet['name']}\n{_FENCE}{lang}\n{snippet['body'].rstrip()}\n{_FENCE}"


def normalize(reading):
    parts = blocks(reading)
    changed = [_split_config(b) for b in parts]
    return "\n\n".join(changed) if parts != changed else reading


def scan_placeholder(block):
    return bool(re.fullmatch(r'<figure\b(?=[^>]*\bdata-ocr="needed")[^>]*>\s*</figure>', block.strip(), re.I))

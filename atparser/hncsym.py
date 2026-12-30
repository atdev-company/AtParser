# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-FileCopyrightText: Copyright (c) 2025-2026 Edward Kim
# SPDX-FileCopyrightText: Copyright (c) 2026 chrisryugj
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0 AND MIT
# Symbol tables taken from rhwp (MIT, (c) Edward Kim) and kordoc (MIT, (c) chrisryugj). See THIRD_PARTY_NOTICES.
"""Maps symbols of Hangul fonts to common characters."""
import re

_CIRC = "⓪①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳㉑㉒㉓㉔㉕㉖㉗㉘㉙㉚㉛㉜㉝㉞㉟㊱㊲㊳㊴㊵㊶㊷㊸㊹㊺㊻㊼㊽㊾㊿"
_DARK = "⓿❶❷❸❹❺❻❼❽❾❿⓫⓬⓭⓮⓯⓰⓱⓲⓳⓴"
_SERIES = (("circle", 0xF0288, 0xF0289, 0xF0292, _CIRC), ("box", 0xF02B0, 0xF02BA, 0xF02C3, _CIRC), ("dark box", 0xF02CD, 0xF02D7, 0xF02E0, _DARK))
_ONE = {0xF003B: "↓", 0xF0090: "✺", 0xF00DA: "[예]", 0xF00E1: "(인)", 0xF012B: "(인)", 0xF02EC: "◇", 0xF02EF: "·", 0xF02FB: "▸", 0xF02FC: "►",
        0xF031C: "■", 0xF03A0: "↵", 0xF03A7: "⊟", 0xF03A8: "⊞", 0xF03C5: "□", 0xF03DA: "□", 0xF03FF: "□", 0xF0806: "┌", 0xF0807: "┬", 0xF0808: "┐",
        0xF080C: "└", 0xF080E: "┘", 0xF080F: "━", 0xF0810: "│", 0xF081C: "┈", 0xF0827: "■", 0xF0832: "═", 0xF0848: "━",
        0xF0852: "“", 0xF0853: "”", 0xF0854: "《", 0xF0855: "》"}
_WING = {0x21: "✏", 0x22: "✂", 0x24: "👓", 0x25: "🔔", 0x26: "📖", 0x28: "☎", 0x29: "✆", 0x2A: "✉", 0x2B: "✉", 0x30: "📁", 0x31: "📂", 0x32: "📄",
         0x33: "📄", 0x36: "⌛", 0x37: "⌨", 0x3A: "🖥", 0x3C: "💾", 0x3F: "✍", 0x41: "✌", 0x42: "👌", 0x43: "👍", 0x44: "👎", 0x45: "☜", 0x46: "☞",
         0x47: "☝", 0x48: "☟", 0x4A: "☺", 0x4C: "☹", 0x4D: "💣", 0x4E: "☠", 0x51: "✈", 0x52: "☼", 0x53: "💧", 0x54: "❄", 0x56: "✞", 0x58: "✠",
         0x59: "✡", 0x5A: "☪", 0x5B: "☯", 0x5D: "☸", 0x6C: "●", 0x6D: "❍", 0x6E: "■", 0x6F: "□", 0x70: "□", 0x71: "❑", 0x72: "❒", 0x73: "⬧",
         0x74: "⧫", 0x75: "◆", 0x76: "❖", 0x77: "⬥", 0x78: "⌧", 0x7A: "⌘", 0x7D: "“", 0x7E: "”", 0x80: "⓪", 0x8B: "⓿", 0x9E: "·", 0x9F: "•",
         0xA0: "▪", 0xA1: "○", 0xA2: "○", 0xA3: "○", 0xA4: "◉", 0xA5: "◎", 0xA7: "▪", 0xA8: "☐", 0xAA: "✦", 0xAB: "★", 0xAC: "✶", 0xAD: "✴",
         0xAE: "✹", 0xAF: "✵", 0xB5: "✪", 0xB6: "✰", 0xB7: "•", 0xD5: "⌫", 0xD6: "⌦", 0xD8: "➢", 0xDC: "➲", 0xDF: "←", 0xE0: "→", 0xE1: "↑",
         0xE2: "↓", 0xE3: "↖", 0xE4: "↗", 0xE5: "↙", 0xE6: "↘", 0xE7: "⬅", 0xE8: "➔", 0xE9: "⬆", 0xEA: "⬇", 0xEF: "⇦", 0xF0: "⇨", 0xF1: "⇧",
         0xF2: "⇩", 0xF3: "⬄", 0xF4: "⇳", 0xFB: "✗", 0xFC: "✓", 0xFD: "☒", 0xFE: "☑"}
_WING.update({0x5E + i: chr(0x2648 + i) for i in range(12)})
_WING.update({0x81 + i: chr(0x2460 + i) for i in range(10)})
_WING.update({0x8C + i: chr(0x2776 + i) for i in range(10)})


def _sign(signs, n):
    return signs[n] if n < len(signs) else _CIRC[n] if n < len(_CIRC) else f"({n})"


_MAP = {chr(0xF000 + k): v for k, v in _WING.items()} | {chr(k): v for k, v in _ONE.items()}
_NUM = {}
for _name, _full, _tens, _units, _signs in _SERIES:
    for _d in range(10):
        _MAP.setdefault(chr(_units + _d), str(_d))
        _NUM[chr(_full + _d)] = (_name, _d)
        _MAP[chr(_full + _d)] = _sign(_signs, _d)
    for _t in range(1, 10):
        _NUM.setdefault(chr(_tens + _t - 1), (_name, _t))
        _MAP.setdefault(chr(_tens + _t - 1), _sign(_signs, _t))
        for _d in range(10):
            _NUM[chr(_tens + _t - 1) + chr(_units + _d)] = (_name, 10 * _t + _d)
            _MAP[chr(_tens + _t - 1) + chr(_units + _d)] = _sign(_signs, 10 * _t + _d)
ANY = re.compile("|".join(f"[{chr(t)}-{chr(t + 8)}][{chr(u)}-{chr(u + 9)}]" for _, _, t, u, _ in _SERIES) + "|[\uf021-\uf0ff\U000f0000-\U000f0fff]")


def number(t):
    return _NUM.get(t[:2]) or _NUM.get(t[:1])


def text(s):
    return ANY.sub(lambda m: _MAP.get(m[0], m[0]), s)


def clean(o):
    if isinstance(o, str):
        return text(o) if ANY.search(o) else o
    if isinstance(o, dict):
        return {k: v if v.__class__ in _ATOM else clean(v) for k, v in o.items()}
    if isinstance(o, list):
        return [v if v.__class__ in _ATOM else clean(v) for v in o]
    if isinstance(o, tuple):
        return tuple(clean(v) for v in o)
    return o


_ATOM = frozenset((int, float, bool, type(None)))

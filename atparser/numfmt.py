"""Number formats of automatic numbering."""
HANGUL = "가나다라마바사아자차카타파하"
JAMO = "ㄱㄴㄷㄹㅁㅂㅅㅇㅈㅊㅋㅌㅍㅎ"
IDEO = "一二三四五六七八九十"
CIRCLED = "①②③④⑤⑥⑦⑧⑨⑩⑪⑫⑬⑭⑮⑯⑰⑱⑲⑳"
CIRCLED_HANGUL = "㉮㉯㉰㉱㉲㉳㉴㉵㉶㉷㉸㉹㉺㉻"
CIRCLED_JAMO = "㉠㉡㉢㉣㉤㉥㉦㉧㉨㉩㉪㉫㉬㉭"
CIRCLED_LATIN_SMALL = "ⓐⓑⓒⓓⓔⓕⓖⓗⓘⓙⓚⓛⓜⓝⓞⓟⓠⓡⓢⓣⓤⓥⓦⓧⓨⓩ"
CIRCLED_LATIN_CAP = "ⒶⒷⒸⒹⒺⒻⒼⒽⒾⒿⓀⓁⓂⓃⓄⓅⓆⓇⓈⓉⓊⓋⓌⓍⓎⓏ"


def roman(n):
    vals = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"),
            (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")]
    out = ""
    for v, s in vals:
        while n >= v:
            out += s
            n -= v
    return out


def _cyc(n, alphabet):
    if n <= 0:
        return str(n)
    return alphabet[(n - 1) % len(alphabet)]


def latin(n, upper=True):
    s = ""
    while n > 0:
        n -= 1
        s = chr(65 + n % 26) + s
        n //= 26
    return s if upper else s.lower()


def ideo(n):
    if 1 <= n <= 10:
        return IDEO[n - 1]
    if n < 100:
        t, o = divmod(n, 10)
        return (IDEO[t - 1] if t > 1 else "") + "十" + (IDEO[o - 1] if o else "")
    return str(n)


def fmt(n, f):
    f = (f or "DIGIT").upper()
    if f in ("DIGIT", "DECIMAL"):
        return str(n)
    if f in ("CIRCLED_DIGIT", "DECIMAL_ENCLOSED_CIRCLE"):
        return CIRCLED[n - 1] if 1 <= n <= len(CIRCLED) else str(n)
    if f in ("ROMAN_CAPITAL", "UPPER_ROMAN", "UPPERROMAN"):
        return roman(n)
    if f in ("ROMAN_SMALL", "LOWER_ROMAN", "LOWERROMAN"):
        return roman(n).lower()
    if f in ("LATIN_CAPITAL", "UPPER_LETTER", "UPPERLETTER"):
        return latin(n, True)
    if f in ("LATIN_SMALL", "LOWER_LETTER", "LOWERLETTER"):
        return latin(n, False)
    if f in ("CIRCLED_LATIN_CAPITAL",):
        return _cyc(n, CIRCLED_LATIN_CAP)
    if f in ("CIRCLED_LATIN_SMALL",):
        return _cyc(n, CIRCLED_LATIN_SMALL)
    if f in ("HANGUL_SYLLABLE", "GANADA"):
        return _cyc(n, HANGUL)
    if f in ("CIRCLED_HANGUL_SYLLABLE",):
        return _cyc(n, CIRCLED_HANGUL)
    if f in ("HANGUL_JAMO", "CHOSUNG"):
        return _cyc(n, JAMO)
    if f in ("CIRCLED_HANGUL_JAMO",):
        return _cyc(n, CIRCLED_JAMO)
    if f in ("KOREAN_DIGITAL",):
        return "".join("영일이삼사오육칠팔구"[int(d)] for d in str(n)) if n < 10 else str(n)
    if f in ("HANGUL_PHONETIC",):
        return "".join("영일이삼사오육칠팔구"[int(d)] for d in str(n)) if n < 10 else str(n)
    if f in ("KOREAN_COUNTING",):
        return ["하나", "둘", "셋", "넷", "다섯", "여섯", "일곱", "여덟", "아홉", "열"][n - 1] if 1 <= n <= 10 else str(n)
    if f in ("IDEOGRAPH", "IDEOGRAPH_TRADITIONAL", "CHINESE_COUNTING", "IDEOGRAPH_DIGITAL"):
        return ideo(n)
    if f in ("CIRCLED_IDEOGRAPH",):
        return ideo(n)
    if f in ("NONE",):
        return ""
    return str(n)

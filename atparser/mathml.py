"""Converts presentation MathML to LaTeX."""
from .omml import UNI, NARY
from .xmlutil import ln


def conv(el):
    n = ln(el)
    kids = [c for c in el if isinstance(c.tag, str) and ln(c) not in ("annotation", "annotation-xml")]
    t = (el.text or "").strip()
    if n in ("math", "mrow", "mstyle", "semantics", "mpadded", "mphantom", "menclose"):
        return " ".join(conv(c) for c in kids)
    if n in ("mi", "mn", "mtext", "ms"):
        s = "".join(UNI.get(ch, ch) for ch in t)
        return r"\text{%s}" % t if n == "mtext" and len(t) > 1 else s
    if n == "mo":
        return NARY.get(t, UNI.get(t, t))
    if n == "msup" and len(kids) == 2:
        return "%s^{%s}" % (conv(kids[0]), conv(kids[1]))
    if n == "msub" and len(kids) == 2:
        return "%s_{%s}" % (conv(kids[0]), conv(kids[1]))
    if n in ("msubsup", "munderover") and len(kids) == 3:
        return "%s_{%s}^{%s}" % (conv(kids[0]), conv(kids[1]), conv(kids[2]))
    if n == "munder" and len(kids) == 2:
        return "%s_{%s}" % (conv(kids[0]), conv(kids[1]))
    if n == "mover" and len(kids) == 2:
        return "%s^{%s}" % (conv(kids[0]), conv(kids[1]))
    if n == "mfrac" and len(kids) == 2:
        return r"\frac{%s}{%s}" % (conv(kids[0]), conv(kids[1]))
    if n == "msqrt":
        return r"\sqrt{%s}" % " ".join(conv(c) for c in kids)
    if n == "mroot" and len(kids) == 2:
        return r"\sqrt[%s]{%s}" % (conv(kids[1]), conv(kids[0]))
    if n == "mfenced":
        return r"\left%s %s \right%s" % (el.get("open", "("), ", ".join(conv(c) for c in kids), el.get("close", ")"))
    if n == "mtable":
        return r"\begin{matrix} %s \end{matrix}" % r" \\ ".join(
            " & ".join(conv(td) for td in tr if isinstance(td.tag, str)) for tr in kids)
    if n == "mspace":
        return " "
    return " ".join(conv(c) for c in kids) or t


def mathml_to_latex(el):
    import re
    return re.sub(r"\s+", " ", conv(el)).strip()

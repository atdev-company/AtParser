"""Converts Office Math to LaTeX."""
import re
from .xmlutil import ln
import re as _re_hoist
_rx1 = _re_hoist.compile('\\\\(?:frac|sum|prod|int|iint|iiint|oint|sqrt|binom|begin|left|underbrace|overline|underline|bigcup|bigcap)\\b')
_rx2 = _re_hoist.compile('\\\\[A-Za-z]+')
_rx3 = _re_hoist.compile('\\{.*\\}')
_rx4 = _re_hoist.compile('\\s+')

UNI = {
    "α": r"\alpha", "β": r"\beta", "γ": r"\gamma", "δ": r"\delta", "ε": r"\epsilon", "ζ": r"\zeta", "η": r"\eta",
    "θ": r"\theta", "ι": r"\iota", "κ": r"\kappa", "λ": r"\lambda", "μ": r"\mu", "ν": r"\nu", "ξ": r"\xi",
    "π": r"\pi", "ρ": r"\rho", "σ": r"\sigma", "τ": r"\tau", "υ": r"\upsilon", "φ": r"\phi", "χ": r"\chi",
    "ψ": r"\psi", "ω": r"\omega", "Γ": r"\Gamma", "Δ": r"\Delta", "Θ": r"\Theta", "Λ": r"\Lambda", "Ξ": r"\Xi",
    "Π": r"\Pi", "Σ": r"\Sigma", "Φ": r"\Phi", "Ψ": r"\Psi", "Ω": r"\Omega", "∞": r"\infty", "±": r"\pm",
    "∓": r"\mp", "×": r"\times", "÷": r"\div", "·": r"\cdot", "≤": r"\leq", "≥": r"\geq", "≠": r"\neq",
    "≈": r"\approx", "≡": r"\equiv", "∈": r"\in", "∉": r"\notin", "⊂": r"\subset", "⊆": r"\subseteq",
    "∪": r"\cup", "∩": r"\cap", "∂": r"\partial", "∇": r"\nabla", "→": r"\rightarrow", "←": r"\leftarrow",
    "⇒": r"\Rightarrow", "⇔": r"\Leftrightarrow", "∀": r"\forall", "∃": r"\exists", "∅": r"\emptyset",
    "…": r"\ldots", "⋯": r"\cdots", "°": r"^{\circ}", "√": r"\surd", "∝": r"\propto", "∠": r"\angle",
    "−": "-", "∗": "*", "′": "'",
}
NARY = {"∑": r"\sum", "∏": r"\prod", "∫": r"\int", "∬": r"\iint", "∭": r"\iiint", "∮": r"\oint", "⋃": r"\bigcup",
        "⋂": r"\bigcap"}
ACC = {"̂": r"\hat", "̃": r"\tilde", "̄": r"\bar", "⃗": r"\vec", "̇": r"\dot", "̈": r"\ddot", "^": r"\hat",
       "~": r"\tilde", "¯": r"\bar", "→": r"\vec"}
FUNCS = {"sin", "cos", "tan", "log", "ln", "exp", "lim", "max", "min", "det", "sec", "csc", "cot", "sinh", "cosh",
         "tanh", "arcsin", "arccos", "arctan"}


def _attr(el, name):
    for k, v in el.attrib.items():
        if k.rsplit("}", 1)[-1] == name:
            return v
    return None


def _child(el, name):
    for c in el:
        if ln(c) == name:
            return c
    return None


def _pr_val(el, pr, prop, default=None):
    p = _child(el, pr)
    if p is None:
        return default
    c = _child(p, prop)
    if c is None:
        return default
    return _attr(c, "val") if _attr(c, "val") is not None else default


TALL = _rx1


def _balanced(t):
    d = 0
    for i, ch in enumerate(t):
        d += (ch == "(") - (ch == ")")
        if d == 0 and i < len(t) - 1:
            return False
        if d < 0:
            return False
    return d == 0


def _nobar(f):
    return f is not None and ln(f) == "f" and _pr_val(f, "fPr", "type") == "noBar"


def _base(s):
    t = s.strip()
    import re
    from .structure import hconv
    if hconv(None, "mathparen") and t.startswith("(") and t.endswith(")") and _balanced(t):
        return t
    if len(t) == 1 or _rx2.fullmatch(t) or _rx3.fullmatch(t):
        return t
    return "{%s}" % t


def conv(el):
    n = ln(el)
    if n in ("oMath", "e", "num", "den", "deg", "sub", "sup", "fName", "lim", "oMathPara"):
        return "".join(conv(c) for c in el)
    if n == "r":
        t = "".join(x.text or "" for x in el if ln(x) == "t")
        s = "".join(UNI.get(ch, ch) + (" " if ch in UNI and UNI[ch].startswith("\\") else "") for ch in t)
        if t.strip() in FUNCS:
            from .structure import hconv
            return ("\\%s " % s.strip()) if hconv(None, "mathfn") else r"\mathrm{%s}" % s
        return s
    if n == "f":
        return r"\frac{%s}{%s}" % (conv(_child(el, "num")), conv(_child(el, "den")))
    if n == "sSup":
        return "%s^{%s}" % (_base(conv(_child(el, "e"))), conv(_child(el, "sup")))
    if n == "sSub":
        return "%s_{%s}" % (_base(conv(_child(el, "e"))), conv(_child(el, "sub")))
    if n == "sSubSup":
        return "%s_{%s}^{%s}" % (_base(conv(_child(el, "e"))), conv(_child(el, "sub")), conv(_child(el, "sup")))
    if n == "sPre":
        return "{}_{%s}^{%s}{%s}" % (conv(_child(el, "sub")), conv(_child(el, "sup")), conv(_child(el, "e")))
    if n == "rad":
        d = _child(el, "deg")
        ds = conv(d) if d is not None else ""
        return r"\sqrt[%s]{%s}" % (ds, conv(_child(el, "e"))) if ds.strip() else r"\sqrt{%s}" % conv(_child(el, "e"))
    if n == "nary":
        ch = _pr_val(el, "naryPr", "chr", "∫")
        op = NARY.get(ch, ch)
        s = op
        sub, sup = _child(el, "sub"), _child(el, "sup")
        if sub is not None and conv(sub).strip():
            s += "_{%s}" % conv(sub)
        if sup is not None and conv(sup).strip():
            s += "^{%s}" % conv(sup)
        return s + " " + conv(_child(el, "e"))
    if n == "d":
        beg = _pr_val(el, "dPr", "begChr", "(")
        end = _pr_val(el, "dPr", "endChr", ")")
        sep = _pr_val(el, "dPr", "sepChr", ",")
        es = [c for c in el if ln(c) == "e"]
        from .structure import hconv
        if hconv(None, "mathparen") and beg == "(" and end == ")" and len(es) == 1:
            kids = [c for c in es[0] if ln(c) != "ctrlPr" and conv(c).strip()]
            if len(kids) == 1 and _nobar(kids[0]):
                return r"\binom{%s}{%s}" % (conv(_child(kids[0], "num")), conv(_child(kids[0], "den")))
        inner = sep.join(conv(c) for c in es)
        if hconv(None, "mathparen") and (beg, end) in (("(", ")"), ("[", "]"), ("|", "|")) and len(es) == 1 and not TALL.search(inner):
            return "%s%s%s" % (beg, inner.strip(), end)
        b = {"{": r"\{", "}": r"\}", "": ".", "|": "|", "‖": r"\|", "⟨": r"\langle", "⟩": r"\rangle"}
        return r"\left%s %s \right%s" % (b.get(beg, beg), inner, b.get(end, end))
    if n == "func":
        from .structure import hconv
        if hconv(None, "mathfn"):
            a_ = conv(_child(el, "e")).strip()
            return "%s %s" % (conv(_child(el, "fName")).strip(), a_)
        return r"%s{%s}" % (conv(_child(el, "fName")), conv(_child(el, "e")))
    if n == "acc":
        ch = _pr_val(el, "accPr", "chr", "̂")
        return r"%s{%s}" % (ACC.get(ch, r"\hat"), conv(_child(el, "e")))
    if n == "bar":
        pos = _pr_val(el, "barPr", "pos", "top")
        return (r"\overline{%s}" if pos == "top" else r"\underline{%s}") % conv(_child(el, "e"))
    if n in ("limLow", "limUpp"):
        e, lim = conv(_child(el, "e")), conv(_child(el, "lim"))
        return r"%s_{%s}" % (e, lim) if n == "limLow" else r"%s^{%s}" % (e, lim)
    if n == "groupChr":
        return r"\underbrace{%s}" % conv(_child(el, "e"))
    if n == "m":
        rows = []
        for mr in el:
            if ln(mr) == "mr":
                rows.append(" & ".join(conv(e) for e in mr if ln(e) == "e"))
        return r"\begin{matrix} %s \end{matrix}" % r" \\ ".join(rows)
    if n == "eqArr":
        return r"\begin{aligned} %s \end{aligned}" % r" \\ ".join(conv(e) for e in el if ln(e) == "e")
    if n in ("box", "borderBox", "phant"):
        return conv(_child(el, "e")) if _child(el, "e") is not None else ""
    if n.endswith("Pr") or n in ("ctrlPr",):
        return ""
    return "".join(conv(c) for c in el)


def omml_to_latex(el):
    import re
    s = conv(el)
    return _rx4.sub(" ", s).strip()

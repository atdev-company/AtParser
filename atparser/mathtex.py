"""Converts MathML elements to LaTeX."""
import re
from lxml import etree
import re as _re_hoist
_rx1 = _re_hoist.compile('[A-Za-z]')
_rx2 = _re_hoist.compile('[A-Za-z0-9.]+')
_rx3 = _re_hoist.compile('[A-Za-z0-9]')
_rx4 = _re_hoist.compile('[\\s\\u00a0]+')
_rx5 = _re_hoist.compile('\\s+')
_rx6 = _re_hoist.compile('[A-Za-z0-9]{1,6}')
_rx7 = _re_hoist.compile('[\\u1100-\\u11ff\\u3130-\\u318f\\uac00-\\ud7af\\u3040-\\u30ff\\u4e00-\\u9fff]')
_rx8 = _re_hoist.compile('[A-Za-z]+')
_rx9 = _re_hoist.compile("[′″‴\\']+")
_rx10 = _re_hoist.compile('\\S')
_rx11 = _re_hoist.compile('\\\\[A-Za-z]+(\\{[^{}]*\\})?')
_rx12 = _re_hoist.compile('(\\\\left)?\\s*\\((?:[^()]|\\([^()]*\\))*\\)|(\\\\left)?\\s*\\[(?:[^\\[\\]])*\\]')
_rx13 = _re_hoist.compile('\\\\frac|\\\\sum|\\\\int|\\\\prod|\\\\begin|\\\\sqrt|\\\\binom|\\\\lim')
_rx14 = _re_hoist.compile('tex|latex', 2)
_rx15 = _re_hoist.compile('\\{\\s*\\\\(?:displaystyle|textstyle)\\s*(.*)\\}', 16)
_rx16 = _re_hoist.compile('^\\\\(?:displaystyle|textstyle)\\s+')
_rx17 = _re_hoist.compile('\\\\[A-Za-z]+|[\\^_]\\{|\\^\\w|_\\w')

GREEK = {c: "\\" + n for c, n in zip("αβγδεζηθικλμνξοπρστυφχψωΓΔΘΛΞΠΣΦΨΩϑϕϵς",
  "alpha beta gamma delta varepsilon zeta eta theta iota kappa lambda mu nu xi o pi rho sigma tau upsilon varphi chi psi omega Gamma Delta Theta Lambda Xi Pi Sigma Phi Psi Omega vartheta phi epsilon varsigma".split())}
GREEK["ο"] = "o"
SYM = {"×": "\\times", "÷": "\\div", "±": "\\pm", "∓": "\\mp", "·": "\\cdot", "⋅": "\\cdot", "∙": "\\cdot", "−": "-", "–": "-", "‐": "-", "≤": "\\leq", "≥": "\\geq",
  "⩽": "\\leq", "⩾": "\\geq", "≠": "\\neq", "≈": "\\approx", "≃": "\\simeq", "≅": "\\cong", "≡": "\\equiv", "∼": "\\sim", "∝": "\\propto", "∞": "\\infty", "∂": "\\partial",
  "∇": "\\nabla", "∑": "\\sum", "∏": "\\prod", "∫": "\\int", "∬": "\\iint", "∮": "\\oint", "√": "\\surd", "∈": "\\in", "∉": "\\notin", "⊂": "\\subset", "⊃": "\\supset",
  "⊆": "\\subseteq", "⊇": "\\supseteq", "∪": "\\cup", "∩": "\\cap", "∅": "\\emptyset", "∀": "\\forall", "∃": "\\exists", "→": "\\rightarrow", "←": "\\leftarrow",
  "↔": "\\leftrightarrow", "⇒": "\\Rightarrow", "⇐": "\\Leftarrow", "⇔": "\\Leftrightarrow", "↑": "\\uparrow", "↓": "\\downarrow", "⇌": "\\rightleftharpoons",
  "⟶": "\\longrightarrow", "⟵": "\\longleftarrow", "…": "\\ldots", "⋯": "\\cdots", "⋮": "\\vdots", "⋱": "\\ddots", "°": "^{\\circ}", "′": "'", "″": "''", "∠": "\\angle",
  "⊥": "\\perp", "∥": "\\parallel", "∧": "\\wedge", "∨": "\\vee", "¬": "\\neg", "≪": "\\ll", "≫": "\\gg", "⊗": "\\otimes", "⊕": "\\oplus", "∘": "\\circ", "∗": "*",
  "⊙": "\\odot", "⟷": "\\longleftrightarrow", "⟹": "\\Longrightarrow", "⟺": "\\Longleftrightarrow", "ℏ": "\\hbar", "ℓ": "\\ell", "ℝ": "\\mathbb{R}", "ℕ": "\\mathbb{N}", "ℤ": "\\mathbb{Z}", "ℚ": "\\mathbb{Q}", "ℂ": "\\mathbb{C}", "⟨": "\\langle", "⟩": "\\rangle",
  "⌈": "\\lceil", "⌉": "\\rceil", "⌊": "\\lfloor", "⌋": "\\rfloor", "‖": "\\|", "∣": "|", "∶": ":", "⁡": "", "⁢": "", "⁣": "", "⁤": "", " ": " ", " ": " ", " ": " ",
  " ": " ", " ": " ", " ": " ", " ": " ", " ": " ", "​": "", "∖": "\\setminus", "↦": "\\mapsto", "⊤": "\\top", "∴": "\\therefore", "∵": "\\because",
  "★": "\\star", "△": "\\triangle", "∆": "\\Delta", "Ω": "\\Omega", "µ": "\\mu", "‰": "\\permil", "%": "\\%", "#": "\\#", "&": "\\&", "_": "\\_", "$": "\\$", "{": "\\{", "}": "\\}"}
BIG = {"\\sum", "\\prod", "\\int", "\\iint", "\\oint", "\\bigcup", "\\bigcap"}
FUNCS = {"sin", "cos", "tan", "cot", "sec", "csc", "log", "ln", "exp", "lim", "max", "min", "sup", "inf", "det", "dim", "arg", "deg", "gcd", "sinh", "cosh", "tanh", "arcsin", "arccos", "arctan", "Pr", "mod", "ker", "lg"}
OPEN = {"(", "[", "|", "⟨", "⌈", "⌊", "{", "‖"}


def ln(e):
    return e.tag.split('}')[-1].split(':')[-1] if isinstance(e.tag, str) else None


def mapch(s):
    out = []
    for ch in s:
        o = ord(ch)
        if ch in GREEK: out.append(GREEK[ch] + " ")
        elif ch in SYM: out.append(SYM[ch] + (" " if SYM[ch].startswith("\\") and SYM[ch][-1].isalpha() else ""))
        elif 0x1D400 <= o <= 0x1D7FF or 0x2100 <= o <= 0x214F:
            import unicodedata
            nm = unicodedata.normalize("NFKC", ch); out.append(nm)
        else: out.append(ch)
    return "".join(out)


def kids(e):
    return [k for k in e if isinstance(k.tag, str)]


def txt(e):
    return "".join(e.itertext()).strip()


def conv(e, env=None):
    t = ln(e)
    ks = kids(e)
    if env and t == "mtable": return c_mtable(e, ks, env)
    f = globals().get("c_" + str(t))
    if f: return f(e, ks)
    return "".join(conv(k) for k in ks) if ks else mapch(txt(e))


def seq(ks):
    out = []; i = 0
    while i < len(ks):
        k = ks[i]
        if ln(k) == "mi" and k.get("mathvariant") == "normal" and _rx1.fullmatch(txt(k)):
            j = i; w = ""
            while j < len(ks) and ln(ks[j]) == "mi" and ks[j].get("mathvariant") == "normal" and _rx1.fullmatch(txt(ks[j])):
                w += txt(ks[j]); j += 1
            if len(w) > 1:
                out.append(("\\" + w) if w in FUNCS and w not in ("mod", "Pr", "deg", "lg") else "\\mathrm{" + w + "}"); i = j; continue
        if ln(k) == "mo" and txt(k) == "{" and i + 1 < len(ks) and _only_table(ks[i + 1]) is not None:
            out.append(conv(_only_table(ks[i + 1]), "cases")); i += 2; continue
        c = conv(k)
        if c != "": out.append(c)
        i += 1
    return _join(out)


_UNARY_PREV = ("=", "+", "-", "(", "[", ",", "\\pm", "\\mp", "\\cdot", "\\times", "<", ">", "\\leq", "\\geq", "\\neq", "\\approx", "\\rightarrow", "\\{", "|", "\\in")


def _join(out):
    res = ""
    prev = None
    unary = False
    for tok in out:
        if prev is None:
            res = tok
        elif unary:
            res += tok
        elif _rx2.fullmatch(prev) and _rx2.fullmatch(tok):
            res += tok
        else:
            res += " " + tok
        unary = tok == "-" and (prev is None or prev in _UNARY_PREV)
        prev = tok
    return res


def _only_table(k):
    if ln(k) == "mtable": return k
    ks = kids(k)
    if ln(k) in ("mrow", "mstyle") and len(ks) == 1: return _only_table(ks[0])
    return None


def grp(e):
    s = conv(e).strip()
    return s if _rx3.fullmatch(s) else "{" + s + "}"


def c_math(e, ks): return seq(ks)
def c_mrow(e, ks): return seq(ks)
def c_mstyle(e, ks): return seq(ks)
def c_mpadded(e, ks): return seq(ks)
def c_mphantom(e, ks): return ""
def c_semantics(e, ks):
    for k in ks:
        if ln(k) not in ("annotation", "annotation-xml"): return conv(k)
    return ""
def c_annotation(e, ks): return ""
def c_mn(e, ks): return mapch(txt(e))
def c_mtext(e, ks):
    t = txt(e)
    if not t: return ""
    if _rx4.fullmatch("".join(e.itertext())): return "\\ "
    if t in FUNCS and t not in ("mod", "Pr", "deg", "lg"): return "\\" + t
    raw = _rx5.sub(" ", "".join(e.itertext()).replace("\u00a0", " "))
    raw = (" " if raw[:1] == " " else "") + t + (" " if raw[-1:] == " " else "")
    if _rx6.fullmatch(t) and raw == t: return t
    return "\\text{" + mapch(raw).replace("\\ldots", "...") + "}"
def c_mspace(e, ks): return "\\,"
def c_ms(e, ks): return "\\text{" + txt(e) + "}"
_CJK = _rx7


def c_mi(e, ks):
    t = txt(e)
    if not t: return ""
    if _CJK.search(t): return "\\text{" + t + "}"
    if len(t) > 1 and t in FUNCS: return "\\" + t if t not in ("mod", "Pr", "deg") and t != "lg" else "\\operatorname{" + t + "}"
    if len(t) > 1 and _rx8.fullmatch(t): return "\\mathrm{" + t + "}"
    mv = e.get("mathvariant")
    s = mapch(t)
    if mv == "normal" and _rx1.fullmatch(t) and False: return "\\mathrm{" + s + "}"
    if mv == "bold" or mv == "bold-italic": return "\\mathbf{" + s + "}"
    if mv == "double-struck": return "\\mathbb{" + s + "}"
    if mv == "script": return "\\mathcal{" + s + "}"
    return s
def c_mo(e, ks):
    t = txt(e)
    if len(t) > 1 and t in FUNCS and t not in ("mod", "Pr", "deg", "lg"): return "\\" + t
    if t in ("∑", "∏", "∫") : return SYM[t]
    if t in ("{", "}", "(", ")", "[", "]", "|"): return {"{": "\\{", "}": "\\}"}.get(t, t)
    if t == "‖": return "\\|"
    return mapch(t).strip() if t else ""
def c_mfrac(e, ks):
    if len(ks) < 2: return seq(ks)
    if e.get("linethickness") in ("0", "0pt"): return "\\binom{" + conv(ks[0]) + "}{" + conv(ks[1]) + "}"
    return "\\frac{" + conv(ks[0]) + "}{" + conv(ks[1]) + "}"
def c_msqrt(e, ks): return "\\sqrt{" + seq(ks) + "}"
def c_mroot(e, ks): return "\\sqrt[" + conv(ks[1]) + "]{" + conv(ks[0]) + "}" if len(ks) > 1 else seq(ks)
def c_msub(e, ks): return base(ks[0]) + "_" + grp(ks[1]) if len(ks) > 1 else seq(ks)
def c_msup(e, ks):
    if len(ks) < 2: return seq(ks)
    if _rx9.fullmatch(txt(ks[1])): return base(ks[0]) + "'" * {"′": 1, "″": 2, "‴": 3}.get(txt(ks[1]), len(txt(ks[1])))
    return base(ks[0]) + "^" + grp(ks[1])
def c_msubsup(e, ks): return base(ks[0]) + "_" + grp(ks[1]) + "^" + grp(ks[2]) if len(ks) > 2 else seq(ks)
def base(k):
    s = conv(k)
    if len(ks_(k)) > 1 and ln(k) in ("mrow",) and not _rx10.fullmatch(s) and not _fenced(s) and not _rx11.fullmatch(s.strip()): return "{" + s + "}"
    return s
def _fenced(s):
    s = s.strip()
    return bool(_rx12.fullmatch(s)) or (s.startswith("\\left") and s.endswith(("\\right)", "\\right]", "\\right|")))
def ks_(k): return kids(k)
def c_munder(e, ks):
    b = conv(ks[0]).strip()
    if b in BIG or b.startswith("\\lim") or b.startswith("\\max") or b.startswith("\\min") or b in ("\\sup", "\\inf"): return b + "_" + grp(ks[1])
    return "\\underset{" + conv(ks[1]) + "}{" + b + "}" if txt(ks[1]) not in ("_", "¯", "‾") else "\\underline{" + b + "}"
def c_mover(e, ks):
    b = conv(ks[0]).strip(); a = txt(ks[1])
    acc = {"¯": "\\overline", "‾": "\\overline", "^": "\\hat", "ˆ": "\\hat", "~": "\\tilde", "˜": "\\tilde", "→": "\\vec", "⃗": "\\vec", "˙": "\\dot", "¨": "\\ddot", ".": "\\dot", "ˉ": "\\bar", "¯": "\\bar", "∼": "\\tilde", "⏞": "\\overbrace"}
    if a and a in "¯‾ˉ―—−-_" and len(a) == 1: return ("\\overline{" if len(txt(ks[0])) > 1 else "\\bar{") + b + "}"
    if a in acc:
        cmd = acc[a]; 
        if cmd == "\\bar" and len(txt(ks[0])) > 1: cmd = "\\overline"
        return cmd + "{" + b + "}"
    if b in BIG: return b + "^" + grp(ks[1])
    return "\\overset{" + conv(ks[1]) + "}{" + b + "}"
def c_munderover(e, ks):
    b = conv(ks[0]).strip()
    if b in BIG or b.startswith("\\lim"): return b + "_" + grp(ks[1]) + "^" + grp(ks[2])
    return "\\overset{" + conv(ks[2]) + "}{\\underset{" + conv(ks[1]) + "}{" + b + "}}"
def c_mmultiscripts(e, ks):
    if not ks: return ""
    out = conv(ks[0]); post = ks[1:]; pre = []
    for i, k in enumerate(post):
        if ln(k) == "mprescripts": pre = post[i + 1:]; post = post[:i]; break
    pr = "".join("{}_{" + conv(pre[i]) + "}^{" + conv(pre[i + 1]) + "}" for i in range(0, len(pre) - 1, 2) if True)
    po = ""
    for i in range(0, len(post) - 1, 2):
        s, p = post[i], post[i + 1]
        if ln(s) != "none": po += "_" + grp(s)
        if ln(p) != "none": po += "^" + grp(p)
    return pr + out + po
def c_mfenced(e, ks):
    o, c = e.get("open", "("), e.get("close", ")")
    sep = e.get("separators", ",")
    if o == "{" and not c and len(ks) == 1 and _only_table(ks[0]) is not None:
        return conv(_only_table(ks[0]), "cases")
    seps = [x for x in sep if not x.isspace()] or [""]
    parts = [conv(k) for k in ks]
    body = parts[0] if parts else ""
    for n_, ptxt in enumerate(parts[1:]):
        body += (seps[min(n_, len(seps) - 1)] + " " if seps[min(n_, len(seps) - 1)] else " ") + ptxt
    big = _rx13.search(body)
    od = o if o not in "{}" else "\\" + o if o else ""
    cd = c if c not in "{}" else "\\" + c if c else ""
    if big or o == "{" or c == "}":
        return "\\left" + (od or ".") + " " + body + " \\right" + (cd or ".")
    return od + body + cd
def c_menclose(e, ks):
    n = e.get("notation", "longdiv")
    if "box" in n or "roundedbox" in n: return "\\boxed{" + seq(ks) + "}"
    if "updiagonalstrike" in n or "horizontalstrike" in n: return "\\cancel{" + seq(ks) + "}"
    if "top" in n: return "\\overline{" + seq(ks) + "}"
    return "\\boxed{" + seq(ks) + "}" if "circle" not in n else seq(ks)
def c_mtable(e, ks, env=None):
    rows = [r for r in ks if ln(r) in ("mtr", "mlabeledtr")]
    body = " \\\\ ".join(" & ".join(conv(c) for c in kids(r)[(1 if ln(r) == "mlabeledtr" else 0):] if ln(c) == "mtd") for r in rows)
    ncol = max((len([c for c in kids(r) if ln(c) == "mtd"]) for r in rows), default=1)
    ca = (e.get("columnalign") or "").split()
    env = env or ("aligned" if ncol == 2 and ca[:2] == ["right", "left"] else "matrix")
    return "\\begin{" + env + "} " + body + " \\end{" + env + "}"
def c_mtr(e, ks): return " & ".join(conv(k) for k in ks)
def c_mtd(e, ks): return seq(ks)
def c_none(e, ks): return ""
def c_mprescripts(e, ks): return ""
def c_maction(e, ks): return conv(ks[0]) if ks else ""
def c_merror(e, ks): return seq(ks)


_TEXENC = _rx14


def _clean_tex(t):
    t = (t or "").strip()
    m = _rx15.fullmatch(t)
    if m: t = m.group(1).strip()
    t = _rx16.sub("", t)
    return _rx5.sub(" ", t).strip()


def given_tex(el):
    for x in el.iter():
        if isinstance(x.tag, str) and ln(x) == "annotation" and _TEXENC.search(x.get("encoding") or ""):
            t = _clean_tex("".join(x.itertext()))
            if t: return t
    a = _clean_tex(el.get("alttext"))
    if a and _rx17.search(a): return a
    return ""


def mathml_to_latex(el):
    s = conv(el)
    return _rx5.sub(" ", s).strip()


def math_tex(el):
    t = given_tex(el)
    if t: return t
    try:
        t = mathml_to_latex(el)
    except Exception:
        t = ""
    if not t:
        t = _clean_tex(el.get("alttext"))
    return t

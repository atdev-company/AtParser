# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
# “본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”
"""Converts Hancom equation script to LaTeX."""
import re
import re as _re_hoist
_rx1 = _re_hoist.compile('"[^"]*"|[A-Za-z]+|\\d+(?:\\.\\d+)?|<=>|->|<-|=>|<=|>=|!=|\\+-|-\\+|<<|>>|\\S')
_rx2 = _re_hoist.compile('\\s+')

GREEK = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu",
         "xi", "omicron", "pi", "rho", "sigma", "tau", "upsilon", "phi", "chi", "psi", "omega"]
SYM = {
    "times": r"\times", "cdot": r"\cdot", "div": r"\div", "pm": r"\pm", "mp": r"\mp", "+-": r"\pm", "-+": r"\mp",
    "leq": r"\leq", "le": r"\leq", "geq": r"\geq", "ge": r"\geq", "neq": r"\neq", "ne": r"\neq", "!=": r"\neq",
    "<=": r"\leq", ">=": r"\geq", "approx": r"\approx", "sim": r"\sim", "simeq": r"\simeq", "equiv": r"\equiv",
    "cong": r"\cong", "propto": r"\propto", "inf": r"\infty", "infinity": r"\infty", "infty": r"\infty",
    "partial": r"\partial", "nabla": r"\nabla", "deg": r"^{\circ}", "angle": r"\angle", "therefore": r"\therefore",
    "because": r"\because", "in": r"\in", "notin": r"\notin", "subset": r"\subset", "supset": r"\supset",
    "subseteq": r"\subseteq", "supseteq": r"\supseteq", "cup": r"\cup", "cap": r"\cap", "emptyset": r"\emptyset",
    "forall": r"\forall", "exist": r"\exists", "exists": r"\exists", "rarrow": r"\rightarrow", "larrow": r"\leftarrow",
    "->": r"\rightarrow", "<-": r"\leftarrow", "=>": r"\Rightarrow", "<=>": r"\Leftrightarrow",
    "lrarrow": r"\leftrightarrow", "uparrow": r"\uparrow", "downarrow": r"\downarrow", "cdots": r"\cdots",
    "ldots": r"\ldots", "vdots": r"\vdots", "ddots": r"\ddots", "prime": r"'", "hbar": r"\hbar", "ell": r"\ell",
    "circ": r"\circ", "bullet": r"\bullet", "star": r"\star", "oplus": r"\oplus", "otimes": r"\otimes",
    "perp": r"\perp", "vee": r"\vee", "wedge": r"\wedge", "neg": r"\neg", "dagger": r"\dagger", "triangle": r"\triangle",
    "<<": r"\ll", ">>": r"\gg", "aleph": r"\aleph", "le_": r"\leq", "smallsum": r"\sum", "sim_": r"\sim",
}
BIG = {"sum": r"\sum", "prod": r"\prod", "coprod": r"\coprod", "int": r"\int", "oint": r"\oint", "dint": r"\iint",
       "tint": r"\iiint", "odint": r"\oiint", "lim": r"\lim", "Lim": r"\lim", "union": r"\bigcup", "inter": r"\bigcap",
       "bigcup": r"\bigcup", "bigcap": r"\bigcap", "max": r"\max", "min": r"\min", "sup": r"\sup", "inf_": r"\inf"}
FUNC = {"sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "log", "ln",
        "exp", "det", "gcd", "mod", "lg", "Pr", "arg", "dim", "ker", "deg_"}
ACCENT = {"hat": r"\hat", "bar": r"\overline", "vec": r"\vec", "dot": r"\dot", "ddot": r"\ddot", "tilde": r"\tilde",
          "acute": r"\acute", "grave": r"\grave", "check": r"\check", "under": r"\underline", "dyad": r"\overleftrightarrow",
          "arch": r"\overset{\frown}"}
MATRIX = {"matrix": "matrix", "pmatrix": "pmatrix", "bmatrix": "bmatrix", "dmatrix": "vmatrix", "cases": "cases",
          "pile": "matrix", "lpile": "matrix", "rpile": "matrix", "eqalign": "aligned"}
DELIM = {"(": "(", ")": ")", "[": "[", "]": "]", "{": r"\{", "}": r"\}", "|": "|", "<": r"\langle", ">": r"\rangle",
         "lceil": r"\lceil", "rceil": r"\rceil", "lfloor": r"\lfloor", "rfloor": r"\rfloor", ".": "."}

TOK = _rx1


def tokenize(s):
    return TOK.findall(s.replace("`", " ").replace("~", " "))


class P:
    def __init__(self, toks):
        self.t = toks
        self.i = 0

    def peek(self):
        return self.t[self.i] if self.i < len(self.t) else None

    def nxt(self):
        x = self.peek()
        self.i += 1
        return x

    def seq(self, stop=()):
        items = []
        while self.peek() is not None and self.peek() not in stop:
            w = self.peek()
            if w.lower() in ("over", "atop"):
                self.nxt()
                num = " ".join(items)
                den = self.seq(stop)
                cmd = r"\frac" if w.lower() == "over" else r"\genfrac{}{}{0pt}{}"
                return "%s{%s}{%s}" % (cmd, num, den)
            items.append(self.atom())
        return " ".join(x for x in items if x)

    def group(self):
        if self.peek() == "{":
            self.nxt()
            s = self.seq(("}",))
            if self.peek() == "}":
                self.nxt()
            return s
        return self.atom(script=False)

    def scripts(self, base):
        while self.peek() in ("^", "_") or (self.peek() or "").lower() in ("sup", "sub"):
            op = self.nxt().lower()
            arg = self.group()
            base = "%s%s{%s}" % (base, "^" if op in ("^", "sup") else "_", arg)
        return base

    def atom(self, script=True):
        w = self.nxt()
        if w is None:
            return ""
        lw = w.lower()
        if w == "{":
            s = self.seq(("}",))
            if self.peek() == "}":
                self.nxt()
            out = "{%s}" % s
        elif w.startswith('"'):
            out = r"\text{%s}" % w.strip('"')
        elif lw == "sqrt":
            out = r"\sqrt{%s}" % self.group()
        elif lw == "root":
            n = self.group()
            if (self.peek() or "").lower() == "of":
                self.nxt()
            out = r"\sqrt[%s]{%s}" % (n, self.group())
        elif w in BIG or lw in ("sum", "prod", "int", "oint", "lim", "union", "inter"):
            out = BIG.get(w, BIG.get(lw, "\\" + lw))
            if (self.peek() or "").lower() == "from":
                self.nxt()
                out += "_{%s}" % self.group()
            if (self.peek() or "").lower() == "to":
                self.nxt()
                out += "^{%s}" % self.group()
        elif lw in ("left",):
            d = self.nxt() or "."
            body = self.seq(("RIGHT", "right"))
            r = "."
            if (self.peek() or "").lower() == "right":
                self.nxt()
                r = self.nxt() or "."
            out = r"\left%s %s \right%s" % (DELIM.get(d, d), body, DELIM.get(r, r))
        elif lw in MATRIX:
            env = MATRIX[lw]
            body = self.group() if self.peek() == "{" else ""
            body = body.replace("#", r" \\ ")
            out = r"\begin{%s} %s \end{%s}" % (env, body, env)
        elif lw in ACCENT:
            out = "%s{%s}" % (ACCENT[lw], self.group())
        elif lw in ("rm", "it", "bold", "bf"):
            arg = self.group()
            out = {"rm": r"\mathrm{%s}", "it": r"\mathit{%s}"}.get(lw, r"\mathbf{%s}") % arg
        elif lw in GREEK:
            out = "\\" + (w if w[0].islower() else (w[0] + w[1:].lower()))
            if w.isupper() and lw in ("alpha", "beta", "epsilon", "zeta", "eta", "iota", "kappa", "mu", "nu",
                                      "omicron", "rho", "tau", "chi"):
                out = w[0]
            elif w.isupper():
                out = "\\" + w[0] + w[1:].lower()
        elif w in SYM or lw in SYM:
            out = SYM.get(w, SYM.get(lw))
        elif lw in FUNC:
            out = "\\" + lw
        elif w == "#":
            out = r"\\"
        elif w == "&":
            out = "&"
        elif w in ("{", "}"):
            out = ""
        elif w in "%$":
            out = "\\" + w
        else:
            out = w
        return self.scripts(out) if script else out


def hwp_eqn_to_latex(script):
    s = (script or "").strip()
    if not s:
        return ""
    p = P(tokenize(s))
    out = []
    while p.peek() is not None:
        out.append(p.seq(("}",)))
        if p.peek() == "}":
            p.nxt()
    return _rx2.sub(" ", " ".join(out)).strip()

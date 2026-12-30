"""Computes formula cells that have no cached value."""
import io
import re
import zipfile

_REF = re.compile(r"^\$?([A-Z]{1,3})\$?(\d+)$")
_TOK = re.compile(r"\s*(?:(?P<num>\d+\.?\d*(?:[eE][+-]?\d+)?|\.\d+)|(?P<str>\"(?:[^\"]|\"\")*\")|(?P<ref>(?:(?:'(?:[^']|'')+'|[A-Za-z0-9_.]+)!)?\$?[A-Za-z]{1,3}\$?\d+(?::\$?[A-Za-z]{1,3}\$?\d+)?)"
                  r"|(?P<name>[A-Za-z_][A-Za-z0-9_.]*)\s*\(|(?P<bool>TRUE|FALSE)\b|(?P<op><=|>=|<>|[-+*/^&=<>(),%]))")


class _Unsupported(Exception):
    pass


def _col(s):
    n = 0
    for ch in s:
        n = n * 26 + ord(ch) - 64
    return n


def _colname(n):
    s = ""
    while n:
        n, r = divmod(n - 1, 26)
        s = chr(65 + r) + s
    return s


class _Book:
    def __init__(self, sheets):
        self.sheets = sheets
        self.forms = {}
        self.done = {}
        self.busy = set()

    def cell(self, sh, r, c):
        key = (sh, r, c)
        if key in self.forms:
            if key in self.done:
                return self.done[key]
            if key in self.busy:
                raise _Unsupported("circular")
            self.busy.add(key)
            try:
                v = _Eval(self, sh, self.forms[key]).run()
            finally:
                self.busy.discard(key)
            self.done[key] = v
            return v
        return self.sheets.get(sh, {}).get((r, c))


def _num(v):
    if v is None or v == "":
        return 0.0
    if isinstance(v, bool):
        return 1.0 if v else 0.0
    if isinstance(v, (int, float)):
        return float(v)
    try:
        return float(v)
    except (TypeError, ValueError):
        raise _Unsupported("not a number")


def _flat(args):
    for a in args:
        if isinstance(a, list):
            for x in a:
                yield x
        else:
            yield a


class _Eval:
    def __init__(self, book, sheet, text):
        self.b, self.sheet = book, sheet
        self.toks = []
        pos = 0
        text = text.lstrip("=")
        while pos < len(text):
            m = _TOK.match(text, pos)
            if not m or m.end() == pos:
                if text[pos:].strip() == "":
                    break
                raise _Unsupported("token")
            pos = m.end()
            k = m.lastgroup
            self.toks.append((k, m.group(k)))
        self.i = 0

    def run(self):
        v = self.expr(0)
        if self.i != len(self.toks):
            raise _Unsupported("trailing")
        if isinstance(v, list):
            v = v[0] if v else None
        return v

    def peek(self):
        return self.toks[self.i] if self.i < len(self.toks) else (None, None)

    def take(self):
        t = self.peek()
        self.i += 1
        return t

    _PREC = {"=": 1, "<": 1, ">": 1, "<=": 1, ">=": 1, "<>": 1, "&": 2, "+": 3, "-": 3, "*": 4, "/": 4, "^": 5}

    def expr(self, minp):
        left = self.unary()
        while True:
            k, v = self.peek()
            if k != "op" or v not in self._PREC or self._PREC[v] < minp:
                return left
            p = self._PREC[v]
            self.take()
            right = self.expr(p + 1)
            left = self.binop(v, left, right)

    def scalar(self, v):
        if isinstance(v, list):
            if len(v) != 1:
                raise _Unsupported("array")
            return v[0]
        return v

    def binop(self, op, a, b):
        a, b = self.scalar(a), self.scalar(b)
        if op == "&":
            return self.text(a) + self.text(b)
        if op in ("=", "<", ">", "<=", ">=", "<>"):
            if isinstance(a, str) or isinstance(b, str):
                a, b = self.text(a).lower(), self.text(b).lower()
            else:
                a, b = _num(a), _num(b)
            return {"=": a == b, "<": a < b, ">": a > b, "<=": a <= b, ">=": a >= b, "<>": a != b}[op]
        x, y = _num(a), _num(b)
        if op == "+":
            return x + y
        if op == "-":
            return x - y
        if op == "*":
            return x * y
        if op == "/":
            if y == 0:
                raise _Unsupported("div0")
            return x / y
        return x ** y

    @staticmethod
    def text(v):
        if v is None:
            return ""
        if isinstance(v, bool):
            return "TRUE" if v else "FALSE"
        if isinstance(v, float) and v == int(v) and abs(v) < 1e15:
            return str(int(v))
        return str(v)

    def unary(self):
        k, v = self.peek()
        if k == "op" and v in "+-":
            self.take()
            x = self.unary()
            return -_num(self.scalar(x)) if v == "-" else x
        x = self.atom()
        while self.peek() == ("op", "%"):
            self.take()
            x = _num(self.scalar(x)) / 100.0
        return x

    def atom(self):
        k, v = self.take()
        if k == "num":
            return float(v)
        if k == "str":
            return v[1:-1].replace('""', '"')
        if k == "bool":
            return v == "TRUE"
        if k == "ref":
            return self.ref(v)
        if k == "op" and v == "(":
            x = self.expr(0)
            if self.take() != ("op", ")"):
                raise _Unsupported("paren")
            return x
        if k == "name":
            args = []
            if self.peek() == ("op", ")"):
                self.take()
            else:
                while True:
                    args.append(self.expr(0))
                    t = self.take()
                    if t == ("op", ")"):
                        break
                    if t != ("op", ","):
                        raise _Unsupported("args")
            return self.func(v.upper(), args)
        raise _Unsupported("atom")

    def ref(self, s):
        sh = self.sheet
        if "!" in s:
            sh, s = s.rsplit("!", 1)
            sh = sh[1:-1].replace("''", "'") if sh.startswith("'") else sh
            if sh not in self.b.sheets:
                raise _Unsupported("sheet")
        parts = s.upper().split(":")
        m = [_REF.match(p) for p in parts]
        if not all(m):
            raise _Unsupported("ref")
        r0, c0 = int(m[0].group(2)), _col(m[0].group(1))
        if len(m) == 1:
            return self.b.cell(sh, r0, c0)
        r1, c1 = int(m[1].group(2)), _col(m[1].group(1))
        if (r1 - r0 + 1) * (c1 - c0 + 1) > 200000:
            raise _Unsupported("big")
        return [self.b.cell(sh, r, c) for r in range(min(r0, r1), max(r0, r1) + 1) for c in range(min(c0, c1), max(c0, c1) + 1)]

    def func(self, n, a):
        nums = lambda: [float(x) for x in _flat(a) if isinstance(x, (int, float)) and not isinstance(x, bool)]  # noqa: E731
        if n == "SUM":
            return sum(nums())
        if n == "AVERAGE":
            v = nums()
            if not v:
                raise _Unsupported("avg0")
            return sum(v) / len(v)
        if n in ("MIN", "MAX"):
            v = nums()
            return (min(v) if n == "MIN" else max(v)) if v else 0.0
        if n == "COUNT":
            return float(len(nums()))
        if n == "COUNTA":
            return float(sum(1 for x in _flat(a) if x is not None and x != ""))
        if n in ("ROUND", "ROUNDUP", "ROUNDDOWN") and len(a) in (1, 2):
            x, d = _num(self.scalar(a[0])), int(_num(self.scalar(a[1]))) if len(a) == 2 else 0
            f = 10.0 ** d
            import math
            y = abs(x) * f
            if n == "ROUND":
                y = math.floor(y + 0.5 + 1e-9)
            elif n == "ROUNDUP":
                y = math.ceil(y - 1e-9)
            else:
                y = math.floor(y + 1e-9)
            return math.copysign(y / f, x) if y else 0.0
        if n == "ABS" and len(a) == 1:
            return abs(_num(self.scalar(a[0])))
        if n == "IF" and 2 <= len(a) <= 3:
            c = self.scalar(a[0])
            c = bool(_num(c)) if not isinstance(c, str) else bool(c)
            return self.scalar(a[1]) if c else (self.scalar(a[2]) if len(a) == 3 else False)
        if n == "AND":
            return all(bool(_num(x)) for x in _flat(a) if x is not None and x != "")
        if n == "OR":
            return any(bool(_num(x)) for x in _flat(a) if x is not None and x != "")
        if n == "NOT" and len(a) == 1:
            return not bool(_num(self.scalar(a[0])))
        if n in ("CONCATENATE", "CONCAT"):
            return "".join(self.text(x) for x in _flat(a))
        if n == "SUMPRODUCT" and len(a) == 2 and isinstance(a[0], list) and isinstance(a[1], list) and len(a[0]) == len(a[1]):
            return sum(_num(x) * _num(y) for x, y in zip(a[0], a[1]))
        raise _Unsupported("function " + n)


_CELL = re.compile(rb"<c\b([^>]*?)(/>|>(.*?)</c>)", re.S)
_ATTR = re.compile(rb'([A-Za-z:]+)="([^"]*)"')
_F = re.compile(rb"<f\b([^>]*?)(?:/>|>(.*?)</f>)", re.S)
_V = re.compile(rb"<v>(.+?)</v>", re.S)


def _unesc(b):
    s = b.decode("utf8", "replace")
    return s.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", '"').replace("&apos;", "'").replace("&amp;", "&")


def _esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def _sheet_parts(z):
    import xml.etree.ElementTree as ET
    wb = ET.fromstring(z.read("xl/workbook.xml"))
    ns = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main", "r": "http://schemas.openxmlformats.org/officeDocument/2006/relationships"}
    rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
    tgt = {r.get("Id"): r.get("Target") for r in rels}
    out = []
    for s in wb.find("m:sheets", ns):
        t = tgt.get(s.get("{%s}id" % ns["r"]))
        if t:
            t = t.lstrip("/")
            out.append((s.get("name"), t if t.startswith("xl/") else "xl/" + t))
    return out


def fill(path):
    try:
        z = zipfile.ZipFile(path)
    except Exception:  # noqa: BLE001
        return None
    try:
        names = set(z.namelist())
        if "xl/workbook.xml" not in names or "xl/_rels/workbook.xml.rels" not in names:
            return None
        parts = _sheet_parts(z)
        data = {p: z.read(p) for _, p in parts if p in names}
        need = [p for p, d in data.items() if b"<f" in d]
        if not need:
            return None
        sst = []
        if "xl/sharedStrings.xml" in names:
            import xml.etree.ElementTree as ET
            for si in ET.fromstring(z.read("xl/sharedStrings.xml")):
                sst.append("".join(t.text or "" for t in si.iter() if t.tag.endswith("}t")))
        book = _Book({})
        todo = []
        for name, p in parts:
            if p not in data:
                continue
            vals = book.sheets.setdefault(name, {})
            for m in _CELL.finditer(data[p]):
                attrs = dict(_ATTR.findall(m.group(1)))
                ref = _REF.match(attrs.get(b"r", b"").decode().upper())
                if not ref:
                    continue
                rc = (int(ref.group(2)), _col(ref.group(1)))
                body = m.group(3) or b""
                f = _F.search(body)
                v = _V.search(body)
                t = attrs.get(b"t", b"n").decode()
                if v is not None:
                    raw = _unesc(v.group(1))
                    if t == "s":
                        try:
                            vals[rc] = sst[int(raw)]
                        except (ValueError, IndexError):
                            vals[rc] = None
                    elif t in ("str", "e"):
                        vals[rc] = raw
                    elif t == "b":
                        vals[rc] = raw == "1"
                    else:
                        try:
                            vals[rc] = float(raw)
                        except ValueError:
                            vals[rc] = raw
                elif t == "inlineStr":
                    vals[rc] = "".join(_unesc(x) for x in re.findall(rb"<t[^>]*>(.*?)</t>", body, re.S))
                if f is not None and v is None and f.group(2):
                    book.forms[(name, rc[0], rc[1])] = _unesc(f.group(2))
                    todo.append((name, p, m, rc))
        if not todo:
            return None
        res = {}
        for name, p, m, rc in todo:
            try:
                val = book.cell(name, rc[0], rc[1])
            except (_Unsupported, RecursionError, OverflowError, ValueError, ZeroDivisionError, TypeError):
                continue
            if isinstance(val, list):
                continue
            res[(p, m.start())] = (m, val)
        if not res:
            return None
        newdata = {}
        for p in need:
            d = data[p]
            pieces, last = [], 0
            for (pp, st), (m, val) in sorted((k, v) for k, v in res.items() if k[0] == p):
                cell = m.group(0)
                if val is None:
                    continue
                if isinstance(val, bool):
                    t, vt = "b", "1" if val else "0"
                elif isinstance(val, str):
                    t, vt = "str", _esc(val)
                else:
                    fv = float("%.15g" % float(val))
                    t, vt = None, repr(fv) if fv != int(fv) or abs(fv) >= 1e15 else str(int(fv))
                head = re.sub(rb'\s+t="[^"]*"', b"", m.group(1))
                if t:
                    head += b' t="' + t.encode() + b'"'
                new = b"<c" + head + b">" + (_F.search(m.group(3)).group(0)) + b"<v>" + vt.encode("utf8") + b"</v></c>"
                pieces.append(d[last:m.start()])
                pieces.append(new)
                last = m.end()
            pieces.append(d[last:])
            newdata[p] = b"".join(pieces)
        buf = io.BytesIO()
        with zipfile.ZipFile(buf, "w", zipfile.ZIP_DEFLATED) as out:
            for info in z.infolist():
                out.writestr(info.filename, newdata.get(info.filename, z.read(info.filename)))
        return buf.getvalue()
    except Exception:  # noqa: BLE001
        return None
    finally:
        z.close()

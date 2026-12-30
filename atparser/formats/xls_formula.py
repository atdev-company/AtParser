"""Evaluates formulas of binary Excel workbooks."""
import math
import re
import struct
import re as _re_hoist
_rx1 = _re_hoist.compile('^\\s*[+-]?(\\d+\\.?\\d*|\\.\\d+)([eE][+-]?\\d+)?\\s*$')
_rx2 = _re_hoist.compile(' +')
_rx3 = _re_hoist.compile('^(<>|<=|>=|=|<|>)?(.*)$', 16)

_U16 = struct.Struct("<H").unpack_from
_F64 = struct.Struct("<d").unpack_from


class NoEval(Exception):
    pass


class Err:
    __slots__ = ("code",)

    def __init__(self, code):
        self.code = code

    def __repr__(self):
        return "Err(%#x)" % self.code


E_NULL, E_DIV0, E_VALUE, E_REF, E_NAME, E_NUM, E_NA = (Err(c) for c in (0x00, 0x07, 0x0F, 0x17, 0x1D, 0x24, 0x2A))
_ERRS = {e.code: e for e in (E_NULL, E_DIV0, E_VALUE, E_REF, E_NAME, E_NUM, E_NA)}


def err(code):
    return _ERRS.get(code, E_VALUE)


class Rng:
    __slots__ = ("s", "r0", "c0", "r1", "c1")

    def __init__(self, s, r0, c0, r1, c1):
        self.s, self.r0, self.c0, self.r1, self.c1 = s, r0, c0, r1, c1


_FIXED = {2: 1, 3: 1, 10: 0, 15: 1, 16: 1, 17: 1, 18: 1, 19: 0, 20: 1, 21: 1, 22: 1, 23: 1, 24: 1, 25: 1, 26: 1, 27: 2,
          30: 2, 31: 3, 32: 1, 33: 1, 34: 0, 35: 0, 38: 1, 39: 2, 65: 3, 67: 1, 68: 1, 69: 1, 76: 1, 77: 1, 97: 2, 98: 1,
          99: 1, 111: 1, 112: 1, 113: 1, 114: 1, 117: 2, 118: 1, 121: 1, 126: 1, 127: 1, 128: 1, 129: 1, 130: 1, 131: 1,
          190: 1, 198: 1, 212: 2, 213: 2, 337: 2, 346: 2, 347: 1, 105: 1, 119: 4, 184: 1, 48: 2, 342: 1, 343: 1}
_VOLATILE = {74, 221, 78, 148, 63, 141, 140}
_SZ = {0x01: 4, 0x02: 4, 0x1C: 1, 0x1D: 1, 0x1E: 2, 0x1F: 8, 0x20: 7, 0x23: 4, 0x24: 4, 0x25: 8, 0x26: 6, 0x27: 6, 0x28: 6,
       0x29: 2, 0x2A: 4, 0x2B: 8, 0x2C: 4, 0x2D: 8, 0x39: 6, 0x3A: 6, 0x3B: 10, 0x3C: 6, 0x3D: 10}

_trees = {}
_E48 = 1.0 / (16777216.0 * 16777216.0)


def approx_equal(a, b):
    if a == b:
        return True
    return abs(a - b) < abs(a) * _E48


def approx_value(x):
    if x == 0 or x != x or x in (float("inf"), float("-inf")):
        return x
    return float("%.15g" % x)


def parse_tree(rgce):
    t = _trees.get(rgce)
    if t is not None:
        return t
    t = _parse(rgce)
    if len(_trees) < 20000:
        _trees[rgce] = t
    return t


def _parse(r):
    st = []
    i, n = 0, len(r)
    try:
        while i < n:
            t = r[i]
            if t == 0x01 or t == 0x02:
                if len(st) or i + 5 != n:
                    raise NoEval("ptgExp / ptgTbl inside expression")
                st.append(("exp", _U16(r, i + 1)[0], _U16(r, i + 3)[0]))
                i += 5
            elif t == 0x03 or 0x04 <= t <= 0x0E:
                b = st.pop()
                a = st.pop()
                st.append(("op", t, a, b))
                i += 1
            elif t == 0x0F or t == 0x10:
                raise NoEval("intersection / union")
            elif t == 0x11:
                b = st.pop()
                a = st.pop()
                st.append(("range", a, b))
                i += 1
            elif t == 0x12 or t == 0x13 or t == 0x14:
                st.append(("un", t, st.pop()))
                i += 1
            elif t == 0x15:
                i += 1
            elif t == 0x16:
                st.append(("miss",))
                i += 1
            elif t == 0x17:
                cch, fl = r[i + 1], r[i + 2]
                if fl & 1:
                    s = r[i + 3:i + 3 + 2 * cch].decode("utf-16-le", "replace")
                    i += 3 + 2 * cch
                else:
                    s = r[i + 3:i + 3 + cch].decode("latin-1")
                    i += 3 + cch
                st.append(("str", s))
            elif t == 0x19:
                ty = r[i + 1]
                if ty & 4:
                    nn = _U16(r, i + 2)[0]
                    i += 4 + (nn + 1) * 2
                elif ty & 0x10:
                    st.append(("func", 4, [st.pop()]))
                    i += 4
                else:
                    i += 4
            elif t == 0x1C:
                st.append(("err", r[i + 1]))
                i += 2
            elif t == 0x1D:
                st.append(("bool", bool(r[i + 1])))
                i += 2
            elif t == 0x1E:
                st.append(("num", float(_U16(r, i + 1)[0])))
                i += 3
            elif t == 0x1F:
                st.append(("num", _F64(r, i + 1)[0]))
                i += 9
            elif t >= 0x20:
                b = (t & 0x1F) | 0x20
                if b == 0x21:
                    fid = _U16(r, i + 1)[0]
                    if fid not in _FIXED:
                        raise NoEval("function %d" % fid)
                    k = _FIXED[fid]
                    args = [st.pop() for _ in range(k)][::-1]
                    st.append(("func", fid, args))
                    i += 3
                elif b == 0x22:
                    k = r[i + 1] & 0x7F
                    fid = _U16(r, i + 2)[0] & 0x7FFF
                    args = [st.pop() for _ in range(k)][::-1]
                    st.append(("func", fid, args))
                    i += 4
                elif b == 0x23:
                    st.append(("name", _U16(r, i + 1)[0]))
                    i += 5
                elif b == 0x24 or b == 0x2C:
                    row, col = _U16(r, i + 1)[0], _U16(r, i + 3)[0]
                    st.append(("ref", None, row, col & 0xFF, bool(col & 0x8000), bool(col & 0x4000), b == 0x2C))
                    i += 5
                elif b == 0x25 or b == 0x2D:
                    r0, r1, c0, c1 = _U16(r, i + 1)[0], _U16(r, i + 3)[0], _U16(r, i + 5)[0], _U16(r, i + 7)[0]
                    st.append(("area", None, r0, c0 & 0xFF, r1, c1 & 0xFF, bool(c0 & 0x8000), bool(c0 & 0x4000),
                               bool(c1 & 0x8000), bool(c1 & 0x4000), b == 0x2D))
                    i += 9
                elif b == 0x3A:
                    ix = _U16(r, i + 1)[0]
                    row, col = _U16(r, i + 3)[0], _U16(r, i + 5)[0]
                    st.append(("ref", ix, row, col & 0xFF, bool(col & 0x8000), bool(col & 0x4000), False))
                    i += 7
                elif b == 0x3B:
                    ix = _U16(r, i + 1)[0]
                    r0, r1, c0, c1 = _U16(r, i + 3)[0], _U16(r, i + 5)[0], _U16(r, i + 7)[0], _U16(r, i + 9)[0]
                    st.append(("area", ix, r0, c0 & 0xFF, r1, c1 & 0xFF, bool(c0 & 0x8000), bool(c0 & 0x4000),
                               bool(c1 & 0x8000), bool(c1 & 0x4000), False))
                    i += 11
                elif b == 0x2A or b == 0x3C:
                    st.append(("err", 0x17))
                    i += 5 if b == 0x2A else 7
                elif b == 0x2B or b == 0x3D:
                    st.append(("err", 0x17))
                    i += 9 if b == 0x2B else 11
                elif b == 0x29:
                    i += 3
                elif b in (0x26, 0x27, 0x28):
                    i += 7
                else:
                    raise NoEval("token %#x" % t)
            else:
                raise NoEval("token %#x" % t)
    except (IndexError, struct.error):
        raise NoEval("bad rgce")
    if len(st) != 1:
        raise NoEval("stack %d" % len(st))
    return st[0]


def _num_text(x):
    if x == int(x) and abs(x) < 1e15:
        return str(int(x))
    s = "%.15g" % x
    if "e" in s:
        ex = int(s.split("e")[1])
        if -11 < ex < 0:
            from decimal import Decimal
            return format(Decimal(s), "f")
        m, e = s.split("e")
        return "%sE%s%02d" % (m, e[0], int(e[1:]))
    return s


_NUMRE = _rx1


class Evaluator:
    def __init__(self, bk):
        self.bk = bk
        self.memo = {}
        self.busy = set()
        self.maxr = {}
        self.maxc = {}

    def used(self, si):
        m = self.maxr.get(si)
        if m is None:
            sh = self.bk.sheets[si]
            self.maxr[si] = max((k[0] for k in sh.cells), default=0)
            self.maxc[si] = max((k[1] for k in sh.cells), default=0)
        return self.maxr[si], self.maxc[si]

    def cell(self, si, r, c):
        key = (si, r, c)
        v = self.memo.get(key)
        if v is not None:
            return v[0]
        sh = self.bk.sheets[si]
        cv = sh.cells.get((r, c))
        if cv is None:
            return None
        if (r, c) in sh.fcells:
            return self.formula_cell(si, r, c)
        k = cv[0]
        if k == "n" or k == "s" or k == "b":
            return cv[1]
        if k == "e":
            return err(cv[1])
        return None

    def formula_cell(self, si, r, c):
        key = (si, r, c)
        v = self.memo.get(key)
        if v is not None:
            return v[0]
        if key in self.busy:
            raise NoEval("circular reference")
        self.busy.add(key)
        try:
            sh = self.bk.sheets[si]
            flags, rgce, cont = sh.fcells[(r, c)]
            if cont:
                raise NoEval("formula continues")
            val = self.eval_rgce(si, r, c, rgce)
        finally:
            self.busy.discard(key)
        self.memo[key] = (val,)
        return val

    def eval_rgce(self, si, r, c, rgce):
        tree = parse_tree(rgce)
        if tree[0] == "exp":
            sh = self.bk.sheets[si]
            m = sh.shr.get((tree[1], tree[2]))
            if m is None:
                for mm in sh.shr.values():
                    if mm[0] <= tree[1] <= mm[1] and mm[2] <= tree[2] <= mm[3] and mm[0] <= r <= mm[1] and mm[2] <= c <= mm[3]:
                        m = mm
                        break
            if m is None:
                if (tree[1], tree[2]) in sh.arr:
                    raise NoEval("array formula")
                raise NoEval("shared formula master missing")
            tree = parse_tree(m[4])
            if tree[0] == "exp":
                raise NoEval("nested ptgExp")
        v = self.ev(tree, si, r, c)
        if isinstance(v, Rng):
            v = self.scalar(v, r, c)
        if v is None:
            v = 0.0
        return v

    def scalar(self, v, r, c):
        if isinstance(v, Rng):
            if v.r0 == v.r1 and v.c0 == v.c1:
                return self.cell(v.s, v.r0, v.c0)
            if v.r0 == v.r1 and v.c0 <= c <= v.c1:
                return self.cell(v.s, v.r0, c)
            if v.c0 == v.c1 and v.r0 <= r <= v.r1:
                return self.cell(v.s, r, v.c0)
            return E_VALUE
        return v

    def num(self, v):
        if v is None:
            return 0.0
        if v is True:
            return 1.0
        if v is False:
            return 0.0
        if isinstance(v, float):
            return v
        if isinstance(v, Err):
            return v
        if isinstance(v, str):
            if _NUMRE.match(v):
                return float(v)
            raise NoEval("text to number")
        raise NoEval("operand")

    def text(self, v):
        if v is None:
            return ""
        if v is True or v is False:
            return "1" if v else "0"
        if isinstance(v, float):
            return _num_text(v)
        return v

    def ref_pos(self, node, r, c):
        _, ix, row, col, rrel, crel, n = node
        if n:
            row = (r + (row - 0x10000 if row >= 0x8000 else row)) & 0xFFFF if rrel else row
            col = (c + (col - 0x100 if col >= 0x80 else col)) & 0xFF if crel else col
        return row, col

    def sheet_of(self, ix, si):
        if ix is None:
            return si
        xti = self.bk.xti
        if ix >= len(xti):
            raise NoEval("bad xti")
        isup, a, b = xti[ix]
        if isup >= len(self.bk.supbooks) or self.bk.supbooks[isup] != 0x0401 or a != b or a < 0 or a >= len(self.bk.sheets):
            raise NoEval("external / multi-sheet reference")
        return a

    def range_cells(self, rg):
        out = []
        mr, mc = self.used(rg.s)
        r1 = min(rg.r1, mr) if rg.r1 >= 0xFFFF else rg.r1
        c1 = min(rg.c1, mc) if rg.c1 >= 0xFF else rg.c1
        for rr in range(rg.r0, r1 + 1):
            out.append([self.cell(rg.s, rr, cc) for cc in range(rg.c0, c1 + 1)])
        return out

    def flat(self, args, si, r, c, strict_text=False):
        out = []
        for a in args:
            v = self.ev(a, si, r, c)
            if isinstance(v, Rng):
                for row in zip(*self.range_cells(v)):
                    for x in row:
                        if isinstance(x, Err):
                            return x
                        if isinstance(x, float):
                            out.append(x)
            else:
                if isinstance(v, Err):
                    return v
                if v is None:
                    continue
                if isinstance(v, str):
                    if _NUMRE.match(v):
                        out.append(float(v))
                        continue
                    if strict_text:
                        return E_VALUE
                    return E_VALUE
                out.append(1.0 if v is True else 0.0 if v is False else v)
        return out

    def ev(self, n, si, r, c):
        k = n[0]
        if k == "num" or k == "str" or k == "bool":
            return n[1]
        if k == "ref":
            row, col = self.ref_pos(n, r, c)
            return Rng(self.sheet_of(n[1], si), row, col, row, col)
        if k == "area":
            _, ix, r0, c0, r1, c1, r0rel, c0rel, r1rel, c1rel, rn = n
            if rn:
                r0 = (r + (r0 - 0x10000 if r0 >= 0x8000 else r0)) & 0xFFFF if r0rel else r0
                r1 = (r + (r1 - 0x10000 if r1 >= 0x8000 else r1)) & 0xFFFF if r1rel else r1
                c0 = (c + (c0 - 0x100 if c0 >= 0x80 else c0)) & 0xFF if c0rel else c0
                c1 = (c + (c1 - 0x100 if c1 >= 0x80 else c1)) & 0xFF if c1rel else c1
            s = self.sheet_of(ix, si)
            return Rng(s, min(r0, r1), min(c0, c1), max(r0, r1), max(c0, c1))
        if k == "err":
            return err(n[1])
        if k == "miss":
            return None
        if k == "op":
            return self.binop(n, si, r, c)
        if k == "un":
            v = self.scalar(self.ev(n[2], si, r, c), r, c)
            if isinstance(v, Err):
                return v
            if n[1] == 0x14:
                x = self.num(v)
                return x if isinstance(x, Err) else x / 100.0
            x = self.num(v)
            if isinstance(x, Err):
                return x
            return -x if n[1] == 0x13 else x
        if k == "range":
            a = self.ev(n[1], si, r, c)
            b = self.ev(n[2], si, r, c)
            if not (isinstance(a, Rng) and isinstance(b, Rng)) or a.s != b.s:
                raise NoEval("range operator")
            return Rng(a.s, min(a.r0, b.r0), min(a.c0, b.c0), max(a.r1, b.r1), max(a.c1, b.c1))
        if k == "name":
            names = self.bk.names
            if n[1] < 1 or n[1] > len(names):
                raise NoEval("defined name index")
            nm, grbit, itab, rg = names[n[1] - 1]
            if grbit & 0x20 or not rg:
                raise NoEval("builtin name")
            t = parse_tree(rg)
            if t[0] not in ("ref", "area", "num", "str", "bool"):
                raise NoEval("defined name expression")
            return self.ev(t, si, r, c)
        if k == "func":
            return self.func(n[1], n[2], si, r, c)
        raise NoEval("node " + k)

    def binop(self, n, si, r, c):
        op = n[1]
        a = self.scalar(self.ev(n[2], si, r, c), r, c)
        b = self.scalar(self.ev(n[3], si, r, c), r, c)
        if isinstance(a, Err):
            return a
        if isinstance(b, Err):
            return b
        if op == 0x08:
            return self.text(a) + self.text(b)
        if op >= 0x09:
            return self.compare(op, a, b)
        x = self.num(a)
        if isinstance(x, Err):
            return x
        y = self.num(b)
        if isinstance(y, Err):
            return y
        try:
            if op == 0x03:
                if ((x < 0 < y) or (y < 0 < x)) and approx_equal(x, -y):
                    return 0.0
                return x + y
            if op == 0x04:
                if approx_equal(x, y):
                    return 0.0
                return x - y
            if op == 0x05:
                return x * y
            if op == 0x06:
                return x / y if y != 0 else E_DIV0
            if op == 0x07:
                if x == 0 and y == 0:
                    return E_NUM
                if x == 0 and y < 0:
                    return E_DIV0
                if x < 0 and y != int(y):
                    return E_NUM
                return x ** y
        except OverflowError:
            return E_NUM
        raise NoEval("operator")

    @staticmethod
    def _cmpkey(v):
        if v is None:
            return None
        if isinstance(v, bool):
            return (0, 1.0 if v else 0.0)
        if isinstance(v, float):
            return (0, v)
        return (1, v.lower())

    def compare(self, op, a, b):
        if a is None:
            a = "" if isinstance(b, str) else 0.0
        if b is None:
            b = "" if isinstance(a, str) else 0.0
        ka, kb = self._cmpkey(a), self._cmpkey(b)
        if ka[0] != kb[0]:
            c = -1 if ka[0] < kb[0] else 1
        elif ka[0] == 0 and approx_equal(ka[1], kb[1]):
            c = 0
        else:
            c = (ka[1] > kb[1]) - (ka[1] < kb[1])
        return 1.0 if {0x09: c < 0, 0x0A: c <= 0, 0x0B: c == 0, 0x0C: c >= 0, 0x0D: c > 0, 0x0E: c != 0}[op] else 0.0

    def func(self, fid, args, si, r, c):
        if fid in _VOLATILE:
            raise NoEval("volatile function %d" % fid)
        f = _FUNCS.get(fid)
        if f is None:
            raise NoEval("function %d" % fid)
        return f(self, args, si, r, c)

    def argv(self, a, si, r, c):
        return self.scalar(self.ev(a, si, r, c), r, c)


def _agg(kind):
    def f(self, args, si, r, c):
        xs = self.flat(args, si, r, c)
        if isinstance(xs, Err):
            return xs
        if kind == "sum":
            return math.fsum(xs) if False else _ksum(xs)
        if kind == "count":
            return float(len(xs))
        if kind == "avg":
            return _ksum(xs) / len(xs) if xs else E_DIV0
        if kind == "min":
            return min(xs) if xs else 0.0
        if kind == "max":
            return max(xs) if xs else 0.0
        if kind == "prod":
            p = 1.0
            for x in xs:
                p *= x
            return p
    return f


def _ksum(xs):
    s = 0.0
    comp = 0.0
    for x in xs:
        t = s + x
        if abs(s) >= abs(x):
            comp += (s - t) + x
        else:
            comp += (x - t) + s
        s = t
    return s + comp


def _count(self, args, si, r, c):
    n = 0
    for a in args:
        v = self.ev(a, si, r, c)
        if isinstance(v, Rng):
            for row in self.range_cells(v):
                for x in row:
                    if isinstance(x, float) and not isinstance(x, bool):
                        n += 1
        elif isinstance(v, float) or (isinstance(v, str) and _NUMRE.match(v)):
            n += 1
    return float(n)


def _counta(self, args, si, r, c):
    n = 0
    for a in args:
        v = self.ev(a, si, r, c)
        if isinstance(v, Rng):
            for row in self.range_cells(v):
                n += sum(1 for x in row if x is not None)
        elif v is not None:
            n += 1
    return float(n)


def _if(self, args, si, r, c):
    if len(args) < 2 or len(args) > 3:
        raise NoEval("IF arity")
    cond = self.argv(args[0], si, r, c)
    if isinstance(cond, Err):
        return cond
    if isinstance(cond, str):
        raise NoEval("IF text condition")
    t = bool(cond) if cond is not None else False
    if t:
        v = self.ev(args[1], si, r, c)
    elif len(args) == 3:
        v = self.ev(args[2], si, r, c)
    else:
        return False
    if isinstance(v, Rng):
        v = self.scalar(v, r, c)
        if v is None:
            return 0.0
    if v is None:
        return 0.0
    return v


def _bool_args(self, args, si, r, c):
    out = []
    for a in args:
        if a[0] == "miss":
            out.append(False)
            continue
        v = self.ev(a, si, r, c)
        if isinstance(v, Rng):
            for row in self.range_cells(v):
                for x in row:
                    if isinstance(x, Err):
                        return x
                    if isinstance(x, bool) or isinstance(x, float):
                        out.append(bool(x))
        else:
            if isinstance(v, Err):
                return v
            if v is None:
                continue
            if isinstance(v, str):
                return E_VALUE
            out.append(bool(v))
    return out


def _and(self, args, si, r, c):
    xs = _bool_args(self, args, si, r, c)
    if isinstance(xs, Err):
        return xs
    if not xs:
        return E_VALUE
    return all(xs)


def _or(self, args, si, r, c):
    xs = _bool_args(self, args, si, r, c)
    if isinstance(xs, Err):
        return xs
    if not xs:
        return E_VALUE
    return any(xs)


def _not(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    if isinstance(v, str):
        return E_VALUE
    return not bool(v) if v is not None else True


def _math1(fn):
    def f(self, args, si, r, c):
        v = self.argv(args[0], si, r, c)
        x = self.num(v)
        if isinstance(x, Err):
            return x
        try:
            return fn(x)
        except (ValueError, OverflowError):
            return E_NUM
    return f


def _round_half_away(x, d):
    m = 10.0 ** d
    y = abs(x) * m
    from decimal import Decimal, ROUND_HALF_UP
    q = Decimal(repr(approx_value(abs(x)))).quantize(Decimal(1).scaleb(-d), rounding=ROUND_HALF_UP) if -d < 30 and d < 30 else Decimal(y)
    res = float(q)
    return -res if x < 0 else res


def _round(mode):
    def f(self, args, si, r, c):
        x = self.num(self.argv(args[0], si, r, c))
        if isinstance(x, Err):
            return x
        d = self.num(self.argv(args[1], si, r, c))
        if isinstance(d, Err):
            return d
        d = int(d)
        if mode == "round":
            if d >= 0:
                return _round_half_away(x, d)
            m = 10.0 ** (-d)
            return _round_half_away(x / m, 0) * m
        from decimal import Decimal, ROUND_DOWN, ROUND_UP
        rd = ROUND_UP if mode == "up" else ROUND_DOWN
        q = Decimal(repr(approx_value(abs(x)))).quantize(Decimal(1).scaleb(-d), rounding=rd) if d >= 0 else \
            (Decimal(repr(approx_value(abs(x)))) / Decimal(10) ** (-d)).quantize(Decimal(1), rounding=rd) * Decimal(10) ** (-d)
        res = float(q)
        return -res if x < 0 else res
    return f


def _mod(self, args, si, r, c):
    x = self.num(self.argv(args[0], si, r, c))
    if isinstance(x, Err):
        return x
    y = self.num(self.argv(args[1], si, r, c))
    if isinstance(y, Err):
        return y
    if y == 0:
        return E_DIV0
    return x - y * math.floor(x / y)


def _power(self, args, si, r, c):
    x = self.num(self.argv(args[0], si, r, c))
    y = self.num(self.argv(args[1], si, r, c))
    for v in (x, y):
        if isinstance(v, Err):
            return v
    try:
        if x == 0 and y < 0:
            return E_DIV0
        if x == 0 and y == 0:
            return E_NUM
        if x < 0 and y != int(y):
            return E_NUM
        return x ** y
    except OverflowError:
        return E_NUM


def _text1(fn):
    def f(self, args, si, r, c):
        v = self.argv(args[0], si, r, c)
        if isinstance(v, Err):
            return v
        return fn(self.text(v))
    return f


def _len(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    return float(len(self.text(v)))


def _left_right(left):
    def f(self, args, si, r, c):
        v = self.argv(args[0], si, r, c)
        if isinstance(v, Err):
            return v
        s = self.text(v)
        n = 1.0
        if len(args) > 1:
            n = self.num(self.argv(args[1], si, r, c))
            if isinstance(n, Err):
                return n
        if n < 0:
            return E_VALUE
        n = int(n)
        return s[:n] if left else (s[len(s) - n:] if n else "")
    return f


def _mid(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    s = self.text(v)
    a = self.num(self.argv(args[1], si, r, c))
    b = self.num(self.argv(args[2], si, r, c))
    for x in (a, b):
        if isinstance(x, Err):
            return x
    if a < 1 or b < 0:
        return E_VALUE
    a = int(a)
    return s[a - 1:a - 1 + int(b)]


def _concat(self, args, si, r, c):
    out = []
    for a in args:
        v = self.argv(a, si, r, c)
        if isinstance(v, Err):
            return v
        out.append(self.text(v))
    return "".join(out)


def _trim(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    return _rx2.sub(" ", self.text(v)).strip(" ")


def _rept(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    n = self.num(self.argv(args[1], si, r, c))
    if isinstance(n, Err):
        return n
    if n < 0:
        return E_VALUE
    return self.text(v) * int(n)


def _is(kind):
    def f(self, args, si, r, c):
        a = args[0]
        v = self.ev(a, si, r, c)
        if isinstance(v, Rng):
            v = self.scalar(v, r, c)
        if kind == "blank":
            return v is None
        if kind == "number":
            return isinstance(v, float)
        if kind == "text":
            return isinstance(v, str)
        if kind == "nontext":
            return not isinstance(v, str)
        if kind == "logical":
            return isinstance(v, bool)
        if kind == "error":
            return isinstance(v, Err)
        if kind == "err":
            return isinstance(v, Err) and v is not E_NA
        if kind == "na":
            return v is E_NA
    return f


def _na(self, args, si, r, c):
    return E_NA


def _true(self, args, si, r, c):
    return True


def _false(self, args, si, r, c):
    return False


def _pi(self, args, si, r, c):
    return math.pi


def _row(self, args, si, r, c):
    if not args:
        return float(r + 1)
    v = self.ev(args[0], si, r, c)
    if isinstance(v, Rng):
        return float(v.r0 + 1)
    return E_VALUE


def _column(self, args, si, r, c):
    if not args:
        return float(c + 1)
    v = self.ev(args[0], si, r, c)
    if isinstance(v, Rng):
        return float(v.c0 + 1)
    return E_VALUE


def _rows(self, args, si, r, c):
    v = self.ev(args[0], si, r, c)
    if isinstance(v, Rng):
        return float(v.r1 - v.r0 + 1)
    return E_VALUE


def _columns(self, args, si, r, c):
    v = self.ev(args[0], si, r, c)
    if isinstance(v, Rng):
        return float(v.c1 - v.c0 + 1)
    return E_VALUE


def _choose(self, args, si, r, c):
    i = self.num(self.argv(args[0], si, r, c))
    if isinstance(i, Err):
        return i
    i = int(i)
    if i < 1 or i >= len(args):
        return E_VALUE
    v = self.ev(args[i], si, r, c)
    return self.scalar(v, r, c) if isinstance(v, Rng) else v


def _match_value(a, b):
    if isinstance(a, str) and isinstance(b, str):
        return a.lower() == b.lower()
    if isinstance(a, bool) or isinstance(b, bool):
        return False
    return isinstance(a, float) and isinstance(b, float) and a == b


def _vlookup(vertical):
    def f(self, args, si, r, c):
        if len(args) < 3:
            raise NoEval("lookup arity")
        key = self.argv(args[0], si, r, c)
        if isinstance(key, Err):
            return key
        rg = self.ev(args[1], si, r, c)
        if not isinstance(rg, Rng):
            return E_VALUE
        idx = self.num(self.argv(args[2], si, r, c))
        if isinstance(idx, Err):
            return idx
        approx = True
        if len(args) > 3:
            ra = self.argv(args[3], si, r, c)
            if isinstance(ra, Err):
                return ra
            if isinstance(ra, str):
                raise NoEval("lookup range arg")
            approx = bool(ra) if ra is not None else False
        rows = self.range_cells(rg)
        if not vertical:
            rows = [list(x) for x in zip(*rows)] if rows else rows
        if idx < 1 or (rows and idx > len(rows[0])):
            return E_REF if rows else E_VALUE
        idx = int(idx) - 1
        if key is None:
            return E_NA
        if not approx:
            for row in rows:
                if _match_value(row[0], key):
                    v = row[idx]
                    return 0.0 if v is None else v
            return E_NA
        keys = [row[0] for row in rows]
        typed = [k for k in keys if isinstance(k, (float, str)) and not isinstance(k, bool)]
        if any(isinstance(k, Err) for k in keys):
            raise NoEval("lookup column with errors")
        same = [k for k in typed if type(k) is type(key)]
        if same != sorted(same, key=lambda x: x.lower() if isinstance(x, str) else x):
            raise NoEval("unsorted approximate lookup")
        best = None
        for i, k in enumerate(keys):
            if type(k) is type(key) and not isinstance(k, bool):
                kk, kq = (k.lower(), key.lower()) if isinstance(k, str) else (k, key)
                if kk <= kq:
                    best = i
                else:
                    break
        if best is None:
            return E_NA
        v = rows[best][idx]
        return 0.0 if v is None else v
    return f


def _index(self, args, si, r, c):
    rg = self.ev(args[0], si, r, c)
    if not isinstance(rg, Rng):
        return E_REF
    ri = self.num(self.argv(args[1], si, r, c)) if len(args) > 1 else 0.0
    ci = self.num(self.argv(args[2], si, r, c)) if len(args) > 2 else 0.0
    for x in (ri, ci):
        if isinstance(x, Err):
            return x
    ri, ci = int(ri), int(ci)
    nrow = rg.r1 - rg.r0 + 1
    ncol = rg.c1 - rg.c0 + 1
    if len(args) == 2:
        if nrow == 1:
            ri, ci = 1, ri
        elif ncol == 1:
            ci = 1
        else:
            raise NoEval("INDEX with one index on a 2-D range")
    if ri < 0 or ci < 0 or ri > nrow or ci > ncol:
        return E_REF
    if ri == 0 and ci == 0:
        return rg
    if ri == 0:
        return Rng(rg.s, rg.r0, rg.c0 + ci - 1, rg.r1, rg.c0 + ci - 1)
    if ci == 0:
        return Rng(rg.s, rg.r0 + ri - 1, rg.c0, rg.r0 + ri - 1, rg.c1)
    return Rng(rg.s, rg.r0 + ri - 1, rg.c0 + ci - 1, rg.r0 + ri - 1, rg.c0 + ci - 1)


def _match(self, args, si, r, c):
    key = self.argv(args[0], si, r, c)
    if isinstance(key, Err):
        return key
    rg = self.ev(args[1], si, r, c)
    if not isinstance(rg, Rng):
        return E_VALUE
    mt = 1.0
    if len(args) > 2:
        mt = self.num(self.argv(args[2], si, r, c))
        if isinstance(mt, Err):
            return mt
    vals = [x for row in self.range_cells(rg) for x in row]
    if mt == 0:
        for i, v in enumerate(vals):
            if _match_value(v, key):
                return float(i + 1)
        return E_NA
    raise NoEval("MATCH approximate")


def _crit(crit):
    if isinstance(crit, float):
        return lambda v: isinstance(v, float) and v == crit
    if isinstance(crit, bool):
        raise NoEval("boolean criterion")
    if not isinstance(crit, str):
        raise NoEval("criterion")
    m = _rx3.match(crit)
    op, rest = m.group(1) or "=", m.group(2)
    if _NUMRE.match(rest):
        x = float(rest)

        def pred(v, op=op, x=x):
            if not isinstance(v, float):
                return op == "<>"
            return {"=": v == x, "<>": v != x, "<": v < x, "<=": v <= x, ">": v > x, ">=": v >= x}[op]
        return pred
    if op in ("<", "<=", ">", ">="):
        raise NoEval("text ordering criterion")
    if "*" in rest or "?" in rest or "~" in rest:
        rx = re.compile("^" + "".join(".*" if ch == "*" else "." if ch == "?" else re.escape(ch) for ch in rest) + "$", re.I | re.S)
        if "~" in rest:
            raise NoEval("wildcard escape")
        if op == "=":
            return lambda v: isinstance(v, str) and rx.match(v) is not None
        return lambda v: not (isinstance(v, str) and rx.match(v) is not None)
    low = rest.lower()
    if op == "=":
        if rest == "":
            return lambda v: v is None or v == ""
        return lambda v: isinstance(v, str) and v.lower() == low
    return lambda v: not (isinstance(v, str) and v.lower() == low)


def _sumif(self, args, si, r, c):
    rg = self.ev(args[0], si, r, c)
    if not isinstance(rg, Rng):
        return E_VALUE
    crit = self.argv(args[1], si, r, c)
    if isinstance(crit, Err):
        return crit
    pred = _crit(crit)
    sr = rg
    if len(args) > 2:
        sr = self.ev(args[2], si, r, c)
        if not isinstance(sr, Rng):
            return E_VALUE
        sr = Rng(sr.s, sr.r0, sr.c0, sr.r0 + (rg.r1 - rg.r0), sr.c0 + (rg.c1 - rg.c0))
    a = self.range_cells(rg)
    b = self.range_cells(sr) if sr is not rg else a
    tot = []
    for ra, rb in zip(a, b):
        for x, y in zip(ra, rb):
            if pred(x):
                if isinstance(y, Err):
                    return y
                if isinstance(y, float):
                    tot.append(y)
    return _ksum(tot)


def _countif(self, args, si, r, c):
    rg = self.ev(args[0], si, r, c)
    if not isinstance(rg, Rng):
        return E_VALUE
    crit = self.argv(args[1], si, r, c)
    if isinstance(crit, Err):
        return crit
    pred = _crit(crit)
    return float(sum(1 for row in self.range_cells(rg) for x in row if pred(x)))


def _countblank(self, args, si, r, c):
    rg = self.ev(args[0], si, r, c)
    if not isinstance(rg, Rng):
        return E_VALUE
    return float(sum(1 for row in self.range_cells(rg) for x in row if x is None or x == ""))


def _sumproduct(self, args, si, r, c):
    arrs = []
    for a in args:
        v = self.ev(a, si, r, c)
        if not isinstance(v, Rng):
            raise NoEval("SUMPRODUCT scalar")
        arrs.append([x for row in self.range_cells(v) for x in row])
    if len({len(x) for x in arrs}) != 1:
        return E_VALUE
    tot = []
    for xs in zip(*arrs):
        p = 1.0
        for x in xs:
            if isinstance(x, Err):
                return x
            p *= x if isinstance(x, float) else 0.0
        tot.append(p)
    return _ksum(tot)


def _date(self, args, si, r, c):
    y, m, d = (self.num(self.argv(a, si, r, c)) for a in args)
    for x in (y, m, d):
        if isinstance(x, Err):
            return x
    import datetime
    y, m, d = int(y), int(m), int(d)
    if y < 0 or y > 9999:
        return E_NUM
    if y < 1900:
        y += 1900
    y += (m - 1) // 12
    m = (m - 1) % 12 + 1
    try:
        return float((datetime.date(y, m, 1) - datetime.date(1899, 12, 30)).days + d - 1)
    except (ValueError, OverflowError):
        return E_NUM


def _datepart(which):
    def f(self, args, si, r, c):
        x = self.num(self.argv(args[0], si, r, c))
        if isinstance(x, Err):
            return x
        import datetime
        try:
            d = datetime.date(1899, 12, 30) + datetime.timedelta(days=int(x))
        except (OverflowError, ValueError):
            return E_NUM
        return float({"y": d.year, "m": d.month, "d": d.day}[which])
    return f


def _abs(x):
    return abs(x)


def _sign(x):
    return 1.0 if x > 0 else -1.0 if x < 0 else 0.0


def _int(x):
    return float(math.floor(approx_value(x)))


def _sqrt(x):
    if x < 0:
        raise ValueError
    return math.sqrt(x)


def _value(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    if isinstance(v, str):
        if _NUMRE.match(v):
            return float(v)
        raise NoEval("VALUE of text")
    return self.num(v)


def _t(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    return v if isinstance(v, (str, Err)) else ""


def _n(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    if isinstance(v, Err):
        return v
    return 0.0 if isinstance(v, str) or v is None else (float(v) if not isinstance(v, bool) else float(v))


def _exact(self, args, si, r, c):
    a = self.argv(args[0], si, r, c)
    b = self.argv(args[1], si, r, c)
    for v in (a, b):
        if isinstance(v, Err):
            return v
    return self.text(a) == self.text(b)


def _substitute(self, args, si, r, c):
    if len(args) != 3:
        raise NoEval("SUBSTITUTE arity")
    s, old, new = (self.argv(a, si, r, c) for a in args)
    for v in (s, old, new):
        if isinstance(v, Err):
            return v
    s, old, new = self.text(s), self.text(old), self.text(new)
    return s.replace(old, new) if old else s


def _find(self, args, si, r, c):
    if len(args) not in (2, 3):
        raise NoEval("FIND arity")
    a = self.argv(args[0], si, r, c)
    b = self.argv(args[1], si, r, c)
    st = 1.0
    if len(args) == 3:
        st = self.num(self.argv(args[2], si, r, c))
    for v in (a, b, st):
        if isinstance(v, Err):
            return v
    a, b = self.text(a), self.text(b)
    st = int(st)
    if st < 1 or st > len(b) + 1:
        return E_VALUE
    i = b.find(a, st - 1)
    return float(i + 1) if i >= 0 else E_VALUE


def _trunc(self, args, si, r, c):
    x = self.num(self.argv(args[0], si, r, c))
    if isinstance(x, Err):
        return x
    d = 0
    if len(args) > 1:
        d = self.num(self.argv(args[1], si, r, c))
        if isinstance(d, Err):
            return d
        d = int(d)
    return _round("down")(self, [("num", x), ("num", float(d))], si, r, c)


def _nums_of(self, args, si, r, c):
    return self.flat(args, si, r, c)


def _median(self, args, si, r, c):
    xs = self.flat(args, si, r, c)
    if isinstance(xs, Err):
        return xs
    if not xs:
        return E_NUM
    xs = sorted(xs)
    n = len(xs)
    return xs[n // 2] if n % 2 else (xs[n // 2 - 1] + xs[n // 2]) / 2.0


def _largesmall(large):
    def f(self, args, si, r, c):
        xs = self.flat(args[:1], si, r, c)
        if isinstance(xs, Err):
            return xs
        k = self.num(self.argv(args[1], si, r, c))
        if isinstance(k, Err):
            return k
        k = int(k)
        if k < 1 or k > len(xs):
            return E_NUM
        xs = sorted(xs, reverse=large)
        return xs[k - 1]
    return f


def _stdev(self, args, si, r, c):
    xs = self.flat(args, si, r, c)
    if isinstance(xs, Err):
        return xs
    n = len(xs)
    if n < 2:
        return E_DIV0
    m = _ksum(xs) / n
    return math.sqrt(_ksum([(x - m) ** 2 for x in xs]) / (n - 1))


def _sumsq(self, args, si, r, c):
    xs = self.flat(args, si, r, c)
    if isinstance(xs, Err):
        return xs
    return _ksum([x * x for x in xs])


def _hyperlink(self, args, si, r, c):
    u = self.argv(args[0], si, r, c)
    if isinstance(u, Err):
        return u
    if len(args) > 1:
        t = self.argv(args[1], si, r, c)
        if isinstance(t, Err):
            return t
        return t if t is not None else 0.0
    return self.text(u)


def _text(self, args, si, r, c):
    v = self.argv(args[0], si, r, c)
    f = self.argv(args[1], si, r, c)
    for x in (v, f):
        if isinstance(x, Err):
            return x
    if isinstance(v, str) or not isinstance(f, str):
        raise NoEval("TEXT of text")
    from . import xlsx as X
    if v is None:
        v = 0.0
    if isinstance(v, bool):
        raise NoEval("TEXT of boolean")
    return X.fmt_number(repr(float(v)), f)


def _deg(self, args, si, r, c):
    x = self.num(self.argv(args[0], si, r, c))
    return x if isinstance(x, Err) else math.degrees(x)


def _rad(self, args, si, r, c):
    x = self.num(self.argv(args[0], si, r, c))
    return x if isinstance(x, Err) else math.radians(x)


_FUNCS = {
    197: _trunc, 227: _median, 325: _largesmall(True), 326: _largesmall(False), 12: _stdev, 321: _sumsq, 359: _hyperlink,
    343: _deg, 342: _rad,
    4: _agg("sum"), 5: _agg("avg"), 6: _agg("min"), 7: _agg("max"), 183: _agg("prod"), 0: _count, 169: _counta,
    1: _if, 36: _and, 37: _or, 38: _not, 34: _true, 35: _false, 10: _na, 19: _pi,
    24: _math1(_abs), 25: _math1(_int), 26: _math1(_sign), 20: _math1(_sqrt), 21: _math1(math.exp), 22: _math1(math.log),
    23: _math1(math.log10), 15: _math1(math.sin), 16: _math1(math.cos), 17: _math1(math.tan), 18: _math1(math.atan),
    27: _round("round"), 212: _round("up"), 213: _round("down"), 39: _mod, 337: _power,
    32: _len, 115: _left_right(True), 116: _left_right(False), 31: _mid, 336: _concat, 118: _trim, 30: _rept,
    112: _text1(lambda s: s.lower()), 113: _text1(lambda s: s.upper()), 117: _exact, 120: _substitute, 124: _find,
    129: _is("blank"), 128: _is("number"), 127: _is("text"), 190: _is("nontext"), 198: _is("logical"), 3: _is("error"),
    126: _is("err"), 2: _is("na"), 8: _row, 9: _column, 76: _rows, 77: _columns, 100: _choose,
    102: _vlookup(True), 101: _vlookup(False), 29: _index, 64: _match, 345: _sumif, 346: _countif, 347: _countblank,
    228: _sumproduct, 65: _date, 67: _datepart("d"), 68: _datepart("m"), 69: _datepart("y"), 33: _value, 130: _t, 131: _n,
}

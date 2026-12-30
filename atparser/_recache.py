"""Loads a table of pre-parsed regular expressions to speed up import."""
import os
import sys

_TABLE = None
_ORIG = None


def _load():
    global _TABLE
    _TABLE = {}
    try:
        import _sre
        import marshal
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "_recache.bin"), "rb") as f:
            hdr, tab = marshal.loads(f.read())
        if hdr == (sys.hexversion, _sre.MAGIC, _sre.CODESIZE, sys.implementation.name):
            _TABLE = tab
    except Exception:  # noqa: BLE001
        _TABLE = {}


def install():
    global _ORIG
    if _ORIG is not None:
        return
    if os.environ.get("ATPARSER_NATIVE", "1") == "0" or "recache" in os.environ.get("ATPARSER_NATIVE_OFF", "").split(","):
        return
    try:
        import re
        import _sre
        from array import array
        comp = re._compiler
        orig = comp.compile
        if getattr(orig, "__module__", None) != "re._compiler":
            return
        sre_compile = _sre.compile
        itemsize = array("I").itemsize

        def compile(p, flags=0, _orig=orig, _sre_compile=sre_compile):
            tab = _TABLE
            if tab is None:
                _load()
                tab = _TABLE
            if tab:
                r = tab.get((p, flags))
                if r is not None:
                    code = array("I")
                    code.frombytes(r[1])
                    return _sre_compile(p, r[0], code.tolist(), r[2], r[3], r[4])
            return _orig(p, flags)

        if itemsize != 4:
            return
        _ORIG = orig
        comp.compile = compile
    except Exception:  # noqa: BLE001
        return

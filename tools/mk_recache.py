# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
"""Builds atparser/_recache.bin (python -I mk_recache.py <pkgroot>): a table of the patterns the package compiles when its modules are imported, so
that import is faster. Nothing but the source goes into the table. Patterns whose parse emits a warning are left out (a table hit would swallow it)."""
import sys, os, re, marshal, warnings
from array import array
import _sre
pkg = sys.argv[1]
os.environ["ATPARSER_NATIVE_OFF"] = "recache"
os.environ.pop("ATPARSER_FIGVLM", None)
sys.path.insert(0, pkg)
REC = {}
orig = re._compiler.compile
def rec(p, flags=0):
    if isinstance(p, (str, bytes)):
        REC[(p, flags)] = 1
    return orig(p, flags)
re._compiler.compile = rec
from atparser import convert  # noqa: F401
import importlib, pkgutil, atparser
for m in pkgutil.walk_packages(atparser.__path__, "atparser."):
    if not m.name.endswith(("__main__", ".worker", ".lodaemon")):
        try:
            importlib.import_module(m.name)
        except ImportError:  # an optional dependency of the page-OCR modes
            pass
re._compiler.compile = orig
P, Cm = re._parser, re._compiler
tab = {}; skipped = 0
for (p, flags) in REC:
    if flags & re.DEBUG: skipped += 1; continue
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        try:
            sp = P.parse(p, flags); code = Cm._code(sp, flags)
        except Exception:
            skipped += 1; continue
    if w: skipped += 1; continue
    gi = sp.state.groupdict; ig = [None] * sp.state.groups
    for k, i in gi.items(): ig[i] = k
    tab[(p, flags)] = (flags | sp.state.flags, array("I", code).tobytes(), sp.state.groups - 1, dict(gi), tuple(ig))
out = os.path.join(pkg, "atparser", "_recache.bin")
with open(out, "wb") as f:
    f.write(marshal.dumps(((sys.hexversion, _sre.MAGIC, _sre.CODESIZE, sys.implementation.name), tab)))
print("patterns", len(REC), "stored", len(tab), "skipped", skipped, "bytes", os.path.getsize(out))

"""Loads the optional native kernels."""
import os

engine = None
OFF = frozenset(x for x in os.environ.get("ATPARSER_NATIVE_OFF", "").split(",") if x)


rs = None
RS_OFF = frozenset(x for x in os.environ.get("ATPARSER_RS_OFF", "").split(",") if x)
if os.environ.get("ATPARSER_RS", "1") != "0" and os.environ.get("ATPARSER_NATIVE", "1") != "0" and __import__("unicodedata").unidata_version == "15.0.0":
    try:
        from . import atparser_rs as rs  # noqa: F401
    except Exception:  # noqa: BLE001
        rs = None


def rs_on(name):
    return rs is not None and name not in RS_OFF and "pdf" not in RS_OFF

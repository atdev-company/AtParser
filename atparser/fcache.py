"""Caches the bytes of the input file for one conversion."""
import os
import threading

_CAP = 262144
_S = threading.local()


def begin(path):
    prev = getattr(_S, "st", None)
    try:
        key = os.fspath(path)
    except TypeError:
        key = None
    _S.st = [key, None, False, None, None]
    return prev


def end(prev):
    _S.st = prev


def read(path, n=-1):
    st = getattr(_S, "st", None)
    if st is not None and st[0] is not None:
        try:
            same = os.fspath(path) == st[0]
        except TypeError:
            same = False
        if same:
            if st[1] is None:
                with open(path, "rb") as f:
                    pre = f.read(_CAP + 1)
                st[2] = len(pre) <= _CAP
                st[1] = pre
            pre = st[1]
            if st[2]:
                return pre if n < 0 else pre[:n]
            if 0 <= n <= _CAP:
                return pre[:n]
    with open(path, "rb") as f:
        return f.read(n)


def share_eml(raw, msg, path=None):
    st = getattr(_S, "st", None)
    if st is not None and st[1] is not None and raw is st[1] and st[2]:
        st[3] = (raw, msg)
    elif st is not None and st[1] is not None and not st[2] and path is not None and st[0] is not None and isinstance(raw, bytes) and len(raw) <= _EMLBIG:
        try:
            if os.fspath(path) == st[0]:
                st[3] = (raw, msg)
        except TypeError:
            pass


_EMLBIG = 64 * 1024 * 1024


def shared_eml(data):
    st = getattr(_S, "st", None)
    if st is not None and st[3] is not None:
        if st[3][0] is data:
            return st[3][1]
        if not st[2] and isinstance(data, bytes) and len(data) == len(st[3][0]) and data == st[3][0]:
            return st[3][1]
    return None


_ZMEM = 1024 * 1024


def zshare(path):
    st = getattr(_S, "st", None)
    if st is None or st[0] is None:
        return None
    try:
        if os.fspath(path) != st[0]:
            return None
    except TypeError:
        return None
    z = st[4]
    if z is None:
        try:
            data = read(path) if os.path.getsize(path) <= _ZMEM else None
        except OSError:
            return None
        z = st[4] = {"data": data, "toc": None, "rd": {}, "rels": {}}
    return z

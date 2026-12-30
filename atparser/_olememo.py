"""Shares one open compound file between format detection and metadata reading."""
import os

_MEMO = [None]


def put(path, ole):
    try:
        st = os.stat(path)
        old, _MEMO[0] = _MEMO[0], (path, st.st_size, st.st_mtime_ns, ole)
    except OSError:
        old, _MEMO[0] = _MEMO[0], None
    if old is not None:
        try:
            old[3].close()
        except Exception:  # noqa: BLE001
            pass


def take(path):
    m, _MEMO[0] = _MEMO[0], None
    if m is None or m[0] != path:
        if m is not None:
            try:
                m[3].close()
            except Exception:  # noqa: BLE001
                pass
        return None
    try:
        st = os.stat(path)
    except OSError:
        return None
    if st.st_size != m[1] or st.st_mtime_ns != m[2]:
        try:
            m[3].close()
        except Exception:  # noqa: BLE001
            pass
        return None
    return m[3]

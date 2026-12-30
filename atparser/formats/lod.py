"""Converts legacy files through a running LibreOffice process."""
import fcntl
import hashlib
import json
import os
import socket
import subprocess
import sys
import tempfile
import time

_IDLE = os.environ.get("ATPARSER_LO_IDLE", "90")
_HERE = os.path.dirname(os.path.abspath(__file__))


def _state(soffice):
    base = os.environ.get("ATPARSER_LO_STATE") or os.path.join(tempfile.gettempdir(), "atparser_lo_%d" % os.getuid())
    key = hashlib.sha1(os.path.realpath(soffice).encode()).hexdigest()[:8]
    d = os.path.join(base, key)
    os.makedirs(d, mode=0o700, exist_ok=True)
    return d, "atparser_lo_%d_%s" % (os.getuid(), hashlib.sha1(d.encode()).hexdigest()[:10])


def _read_pid(state):
    try:
        w, s = open(os.path.join(state, "pid")).read().split()
        return int(w), int(s)
    except (OSError, ValueError):
        return None


def _is_ours(pid, state):
    try:
        cmd = open("/proc/%d/cmdline" % pid, "rb").read()
    except OSError:
        return False
    return state.encode() in cmd


def _sock(name):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(5)
    try:
        s.connect("\0" + name + ".sock")
    except Exception:
        s.close()
        raise
    return s


def _ensure(soffice, state, name, deadline):
    try:
        return _sock(name)
    except OSError:
        pass
    with open(os.path.join(state, "start.lock"), "w") as lk:
        fcntl.flock(lk, fcntl.LOCK_EX)
        try:
            return _sock(name)
        except OSError:
            pass
        deadline = max(deadline, time.time() + 60)
        old = _read_pid(state)
        if old and _is_ours(old[0], state):
            import signal
            try:
                young = os.stat(os.path.join(state, "pid")).st_mtime + 60
            except OSError:
                young = 0
            while time.time() < young and _is_ours(old[0], state):
                try:
                    return _sock(name)
                except OSError:
                    time.sleep(0.2)
            try:
                os.kill(old[0], signal.SIGTERM)
            except OSError:
                pass
            for _ in range(60):
                if not os.path.exists("/proc/%d" % old[0]):
                    break
                time.sleep(0.25)
        try:
            os.unlink(os.path.join(state, "pid"))
        except OSError:
            pass
        subprocess.Popen([sys.executable, "-I", os.path.join(_HERE, "lodaemon.py"), soffice, os.path.join(state, "prof"),
                          name, state, _IDLE], stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         start_new_session=True, close_fds=True)
        while time.time() < deadline:
            time.sleep(0.1)
            try:
                return _sock(name)
            except OSError as e:
                if os.environ.get("ATPARSER_LO_DEBUG"):
                    print("lod connect:", repr(e)[:200], file=sys.stderr)
                continue
    raise RuntimeError("lo daemon did not start")


def convert(soffice, src, out, filt, timeout=300):
    if os.environ.get("ATPARSER_LO_DAEMON", "1") == "0":
        return False
    try:
        state, name = _state(soffice)
        s = _ensure(soffice, state, name, time.time() + 60)
        with s:
            s.settimeout(timeout + 15)
            s.sendall((json.dumps({"src": os.path.abspath(src), "out": os.path.abspath(out), "filt": filt,
                                   "timeout": timeout}) + "\n").encode())
            buf = b""
            while not buf.endswith(b"\n"):
                c = s.recv(4096)
                if not c:
                    return False
                buf += c
        return bool(json.loads(buf).get("ok")) and os.path.exists(out) and os.path.getsize(out) > 0
    except Exception:  # noqa: BLE001
        return False

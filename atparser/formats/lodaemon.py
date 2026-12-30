"""Watchdog that keeps one headless LibreOffice process alive."""
import ctypes
import json
import os
import signal
import socket
import struct
import subprocess
import sys
import threading
import time


def _stop(p):
    for sig in (signal.SIGTERM, signal.SIGKILL):
        if p.poll() is not None:
            break
        try:
            os.killpg(p.pid, sig)
        except OSError:
            pass
        for _ in range(20):
            if p.poll() is not None:
                break
            time.sleep(0.25)
    try:
        os.killpg(p.pid, signal.SIGKILL)
    except OSError:
        pass


def main():
    soffice, prof, name, state, idle = sys.argv[1:6]
    idle = float(idle)

    def pre():
        try:
            ctypes.CDLL("libc.so.6", use_errno=True).prctl(1, signal.SIGTERM, 0, 0, 0)
        except Exception:  # noqa: BLE001
            pass
    p = subprocess.Popen([soffice, "--headless", "--invisible", "--norestore", "--nologo", "--nodefault", "--nolockcheck",
                          "-env:UserInstallation=file://" + prof, "--accept=pipe,name=" + name + ";urp;"],
                         stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                         start_new_session=True, preexec_fn=pre)
    tmp = os.path.join(state, "pid.%d.tmp" % os.getpid())
    with open(tmp, "w") as f:
        f.write("%d %d\n" % (os.getpid(), p.pid))
    os.replace(tmp, os.path.join(state, "pid"))
    stop = [False]
    signal.signal(signal.SIGTERM, lambda *a: stop.__setitem__(0, True))
    srv = None
    try:
        prog = os.path.dirname(soffice)
        sys.path.append(prog)
        os.environ["URE_BOOTSTRAP"] = "vnd.sun.star.pathname:" + os.path.join(prog, "fundamentalrc")
        os.environ["UNO_PATH"] = prog
        import uno
        local = uno.getComponentContext()
        res = local.ServiceManager.createInstanceWithContext("com.sun.star.bridge.UnoUrlResolver", local)
        desktop, t_end = None, time.time() + 60
        while desktop is None and time.time() < t_end and p.poll() is None and not stop[0]:
            try:
                ctx = res.resolve("uno:pipe,name=%s;urp;StarOffice.ComponentContext" % name)
                desktop = ctx.ServiceManager.createInstanceWithContext("com.sun.star.frame.Desktop", ctx)
            except Exception:  # noqa: BLE001
                time.sleep(0.2)
        if desktop is None:
            return
        srv = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        srv.bind("\0" + name + ".sock")
        srv.listen(64)
        srv.settimeout(0.5)
        lock = threading.Lock()
        st = {"inflight": 0, "last": time.time(), "fatal": False}

        def convert(req):
            r = {}

            def work():
                doc = None
                try:
                    pv = uno.createUnoStruct("com.sun.star.beans.PropertyValue")
                    pv.Name, pv.Value = "Hidden", True
                    doc = desktop.loadComponentFromURL(uno.systemPathToFileUrl(req["src"]), "_blank", 0, (pv,))
                    if doc is None:
                        return
                    f = uno.createUnoStruct("com.sun.star.beans.PropertyValue")
                    f.Name, f.Value = "FilterName", req["filt"]
                    doc.storeToURL(uno.systemPathToFileUrl(req["out"]), (f,))
                    r["ok"] = True
                except Exception:  # noqa: BLE001
                    pass
                finally:
                    try:
                        if doc is not None:
                            doc.close(True)
                    except Exception:  # noqa: BLE001
                        try:
                            doc.dispose()
                        except Exception:  # noqa: BLE001
                            pass
            t = threading.Thread(target=work, daemon=True)
            t.start()
            t.join(float(req.get("timeout") or 300))
            if t.is_alive():
                st["fatal"] = True
                return False
            return bool(r.get("ok"))

        def handle(c):
            with c:
                ok = False
                try:
                    cred = c.getsockopt(socket.SOL_SOCKET, socket.SO_PEERCRED, struct.calcsize("3i"))
                    if struct.unpack("3i", cred)[1] != os.getuid():
                        return
                    c.settimeout(30)
                    buf = b""
                    while not buf.endswith(b"\n"):
                        d = c.recv(65536)
                        if not d:
                            return
                        buf += d
                    ok = convert(json.loads(buf))
                except Exception:  # noqa: BLE001
                    ok = False
                finally:
                    with lock:
                        st["inflight"] -= 1
                        st["last"] = time.time()
                try:
                    c.sendall((json.dumps({"ok": ok}) + "\n").encode())
                except OSError:
                    pass

        while not stop[0] and not st["fatal"] and p.poll() is None:
            try:
                c, _ = srv.accept()
            except socket.timeout:
                with lock:
                    if st["inflight"] == 0 and time.time() - st["last"] > idle:
                        break
                continue
            except OSError:
                break
            with lock:
                st["inflight"] += 1
                st["last"] = time.time()
            threading.Thread(target=handle, args=(c,), daemon=True).start()
    except Exception:  # noqa: BLE001
        pass
    finally:
        if srv is not None:
            srv.close()
        _stop(p)
        try:
            os.unlink(os.path.join(state, "pid"))
        except OSError:
            pass
        os._exit(0)


if __name__ == "__main__":
    main()

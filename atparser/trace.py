"""Records which rules fired, when tracing is enabled."""
import os

FIRES = []
ON = os.environ.get("ATPARSER_TRACE") == "1"


def fire(rule, text="", **info):
    if ON:
        d = {"rule": rule, "text": (text or "")[:160]}
        d.update(info)
        FIRES.append(d)


def reset(on=None):
    global ON
    FIRES.clear()
    if on is not None:
        ON = on

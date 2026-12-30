"""atparser converts documents to Markdown and JSON."""
__version__ = "0.1.0"
from . import _recache as _recache  # noqa: E402
_recache.install()


def to_markdown(path, fmt=None, cfg=None, use_vlm=None, *, mode="parser", model=None):
    """Return the Markdown of the document at path."""
    from .mdapi import to_markdown as _tm
    return _tm(path, fmt, cfg, use_vlm, mode=mode, model=model)

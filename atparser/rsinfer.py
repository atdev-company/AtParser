"""Rust kernels of the rule passes after reading."""
from . import _nat


def _on(name):
    rs = _nat.rs
    return rs is not None and hasattr(rs, "inf_wrap") and name not in _nat.RS_OFF and "infer" not in _nat.RS_OFF


def install_headtree(g):
    if _on("inf_numkey"):
        g["num_key"] = _nat.rs.inf_wrap("numkey", g["num_key"], g["_PUANUM"], g["_HWPFAM"])


def install_structure(g):
    if _on("inf_toc"):
        g["_tocref_ids"] = _nat.rs.inf_wrap("toc", g["_tocref_ids"])
    if _on("inf_bullet"):
        g["_bullet_ranks"] = _nat.rs.inf_wrap("bullet", g["_bullet_ranks"])


def _rx(g, name, nl):
    if _on("inf_rx"):
        g[name] = _nat.rs.inf_fastrx(g[name], nl)


def install_structure_rx(g):
    _rx(g, "_rx30", False)
    _rx(g, "_rx58", True)


def install_dxrecall(g):
    _rx(g, "_rx26", False)


def install_ladder(g):
    _rx(g, "_rx5", False)


def install_convert(g):
    if _on("inf_hangul"):
        g["_hangul_share"] = _nat.rs.inf_wrap("hangul", g["_hangul_share"])
    if _on("inf_walk"):
        g["_odt_walk"] = _nat.rs.inf_wrap("odtwalk", g["_odt_walk"])
    if _on("inf_page"):
        g["_propagate_page"] = _nat.rs.inf_wrap("proppage", g["_propagate_page"])


def install_lists(g):
    if _on("inf_lists"):
        g["_lists"] = _nat.rs.inf_wrap("lists", g["_lists"])

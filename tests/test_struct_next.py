"""Structure rules."""
import os
import sys
import unittest
from pathlib import Path

os.environ.setdefault("ATPARSER_RS", "0")
os.environ.setdefault("ATPARSER_NATIVE", "0")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from atparser.formats import html as H  # noqa: E402
from atparser import structure as S  # noqa: E402


def md_of(body, css=""):
    blocks = H.read_html_text("<html><head><style>%s</style></head><body>%s</body></html>" % (css, body))
    return blocks[0] if isinstance(blocks, tuple) else blocks


class TestIndent(unittest.TestCase):
    def test_units(self):
        for a, b in (("1.5em", "3em"), ("20px", "40px"), ("15pt", "30pt"), ("10%", "20%"), ("0.5in", "1in")):
            self.assertLess(H.indent_of_decls("margin-left:" + a), H.indent_of_decls("margin-left:" + b), (a, b))
        self.assertEqual(H.indent_of_decls("color:red"), None)

    def test_class_rule(self):
        d = H.parse_indents(".i1{margin-left:20px}.i2{padding-left:40px}")
        k = sorted(d, key=d.get)
        self.assertEqual(len(d), 2)
        self.assertLess(d[k[0]], d[k[1]])

    def test_list_rank(self):
        bl = md_of('<ul><li>a</li><li style="margin-left:2em">b</li><li style="margin-left:4em">c</li><li>d</li></ul>')
        lv = [b["list"]["level"] for b in bl if b.get("list")]
        self.assertEqual(lv, [0, 1, 2, 0])

    def test_single_indent_is_flat(self):
        bl = md_of('<ul><li style="margin-left:2em">a</li><li style="margin-left:2em">b</li></ul>')
        self.assertEqual([b["list"]["level"] for b in bl if b.get("list")], [0, 0])


class TestCheckbox(unittest.TestCase):
    def test_state(self):
        bl = md_of('<ul><li><input type="checkbox" checked> done</li><li><input type="checkbox"> todo</li></ul>')
        t = [b["text"] for b in bl if b.get("list")]
        self.assertTrue(t[0].startswith("[x]"), t)
        self.assertTrue(t[1].startswith("[ ]"), t)


BODY = "This paragraph is ordinary running text of the document and it is long enough to count as body text."


def P(text, size=11.0, bold=False, **k):
    d = {"t": "p", "text": text, "style": {"size": size, "bold": bold, "italic": False, "font": "X", "color": "#000000"}, "role": "paragraph",
         "pinfo": {"left": 0, "align": "", "style_name": "Normal", "nchars": len(text)}}
    d.update(k)
    return d


def AH(text, size, lv):
    return P(text, size, True, outline=lv, pinfo={"left": 0, "align": "", "style_name": "heading %d" % lv, "nchars": len(text)})


def seq_of(blocks):
    out = []
    for b in blocks:
        if b["t"] == "box":
            out.extend(b["kids"])
        else:
            out.append(b)
    return out


def with_env(val, fn):
    old = os.environ.get("ATPARSER_HCONV")
    os.environ["ATPARSER_HCONV"] = val
    try:
        return fn()
    finally:
        if old is None:
            del os.environ["ATPARSER_HCONV"]
        else:
            os.environ["ATPARSER_HCONV"] = old


class TestBoxCue(unittest.TestCase):
    def heads(self, frame_par, env):
        import copy
        blocks = [P(BODY), P(BODY), P(BODY), {"t": "box", "from": "table1x1", "kids": [frame_par]}, P(BODY)]
        out = with_env(env, lambda: S.infer(copy.deepcopy(blocks), {"_fmt": "docx"}))
        out = out if isinstance(out, list) else out[0]
        return [b["text"] for b in seq_of(out) if b.get("role") == "heading"]

    def test_plain_frame_text(self):
        self.assertEqual(self.heads(P("Jane Roe, Managing Director"), ""), [])
        self.assertEqual(self.heads(P("Jane Roe, Managing Director"), "-boxcue"), ["Jane Roe, Managing Director"])

    def test_bold_frame_text_stays(self):
        self.assertEqual(self.heads(P("Jane Roe, Managing Director", 11.0, True), ""), ["Jane Roe, Managing Director"])


class TestAuthoredContext(unittest.TestCase):
    def cands(self, blocks, texts):
        seq = seq_of(blocks)
        c = []
        for b in seq:
            if b["text"] in texts:
                b["hinfo"] = {"src": "bold" if b["style"]["bold"] else "style", "fam": None}
                c.append(b)
        return c, seq

    def test_frame_lead(self):
        lead = P("Please note", 11.0, True)
        box = {"t": "box", "from": "table1x1", "kids": [lead, P(BODY), P(BODY), P(BODY)]}
        blocks = [AH("Annual Report", 20, 1), P(BODY), AH("Results", 16, 2), box, P(BODY)]
        c, seq = self.cands(blocks, ("Please note", "Annual Report", "Results"))
        keep = S._frame_lead(c, blocks, seq, {}, 11.0)
        self.assertEqual([k["text"] for k in keep], ["Annual Report", "Results"])
        keep = with_env("-framelead", lambda: S._frame_lead(c, blocks, seq, {}, 11.0))
        self.assertEqual(len(keep), 3)

    def test_frame_lead_needs_authored_headings(self):
        lead = P("Please note", 11.0, True)
        box = {"t": "box", "from": "table1x1", "kids": [lead, P(BODY), P(BODY)]}
        blocks = [P(BODY), box, P(BODY)]
        c, seq = self.cands(blocks, ("Please note",))
        self.assertEqual(len(S._frame_lead(c, blocks, seq, {}, 11.0)), 1)

    def test_letterhead(self):
        blocks = [P("Acme Maritime Services", 15.0), AH("Annual Report", 20, 1), P(BODY), AH("Results", 16, 2), P(BODY)]
        c, seq = self.cands(blocks, ("Acme Maritime Services", "Annual Report", "Results"))
        keep = S._frame_lead(c, blocks, seq, {}, 11.0)
        self.assertEqual([k["text"] for k in keep], ["Annual Report", "Results"])
        keep = with_env("-lethead", lambda: S._frame_lead(c, blocks, seq, {}, 11.0))
        self.assertEqual(len(keep), 3)

    def test_letterhead_not_larger_than_title(self):
        blocks = [P("Big Name", 24.0), AH("Annual Report", 20, 1), P(BODY)]
        c, seq = self.cands(blocks, ("Big Name", "Annual Report"))
        self.assertEqual(len(S._frame_lead(c, blocks, seq, {}, 11.0)), 2)


if __name__ == "__main__":
    unittest.main()

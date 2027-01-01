"""A long value in a cell of a data table is not the page's article: the text around the table stays, menus still go."""
import os
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
sys.path.insert(0, ROOT)
from atparser.convert import convert  # noqa: E402

CELL = " ".join("w%d" % i for i in range(600))
AROUND = "<h1>Seals</h1><p>ALPHA before.</p>%s<p>BETA after.</p><p><a href='a.pdf'>OMEGA appendix</a></p>"
TABLES = {
    "headed": "<table><tr><th>k</th><th>v</th></tr><tr><td>one</td><td>%s</td></tr><tr><td>two</td><td>x</td></tr></table>" % CELL,
    "plain": "<table><tr><td>k</td><td>v</td></tr><tr><td>one</td><td>%s</td></tr><tr><td>two</td><td>x</td></tr></table>" % CELL,
    "labelled": "<table><tr><th>Reason</th><td>%s</td></tr><tr><th>Date</th><td>May</td></tr></table>" % CELL,
    "boxed": "<table><tr><th>k</th><th>v</th></tr><tr><td>one</td><td><div>%s</div></td></tr></table>" % CELL,
}
MENU = "".join("<a href='/m%d'>Menu entry %d</a><br>" % (i, i) for i in range(8))
STORY = "".join("<p>The council met on day %d and agreed to repair the north bridge before winter.</p>" % i for i in range(12))
LAYOUT = ("<html><body><table><tr><td colspan='2'>Town Gazette</td></tr><tr><td>%s</td><td>%s</td></tr>"
          "<tr><td colspan='2'>Copyright 2031 Town Gazette</td></tr></table></body></html>") % (MENU, STORY)
TAGGED = ("<html><body><nav><a href='/'>NAVHOME</a></nav><div class='ad-banner'>BUYNOW today</div><div class='post'>%s</div>"
          "<footer>FOOTERLINE all rights reserved</footer></body></html>") % (AROUND % TABLES["headed"])


def markdown(page):
    with tempfile.TemporaryDirectory() as t:
        p = os.path.join(t, "a.html")
        with open(p, "w") as f:
            f.write(page)
        convert(p, t, log=None)
        with open(os.path.join(t, "a.md")) as f:
            return f.read()


class DataCell(unittest.TestCase):
    def test_text_around_a_long_cell_stays(self):
        for name, table in TABLES.items():
            md = markdown("<html><body>%s</body></html>" % (AROUND % table))
            for word in ("ALPHA", "BETA", "OMEGA", "w599"):
                self.assertIn(word, md, (name, word))

    def test_menu_beside_a_story_in_a_layout_table_stays_out(self):
        md = markdown(LAYOUT)
        self.assertIn("day 11", md)
        self.assertNotIn("Menu entry", md)

    def test_menu_footer_and_advert_stay_out(self):
        md = markdown(TAGGED)
        self.assertIn("ALPHA", md)
        for word in ("NAVHOME", "BUYNOW", "FOOTERLINE"):
            self.assertNotIn(word, md)

    def test_both_pipelines_agree(self):
        code = ("import sys,tempfile,os\nfrom atparser.convert import convert\nwith tempfile.TemporaryDirectory() as t:\n"
                "    convert(sys.argv[1], t, log=None)\n    sys.stdout.write(open(os.path.join(t, 'a.md')).read())\n")
        with tempfile.TemporaryDirectory() as t:
            for page in ("<html><body>%s</body></html>" % (AROUND % TABLES["headed"]), LAYOUT, TAGGED):
                p = os.path.join(t, "a.html")
                with open(p, "w") as f:
                    f.write(page)
                a, b = (subprocess.run([sys.executable, "-B", "-c", code, p], cwd=ROOT, capture_output=True, check=True, timeout=90,
                                       env=dict(os.environ, ATPARSER_RS_OFF=off)).stdout for off in ("", "e2e"))
                self.assertEqual(a, b)


if __name__ == "__main__":
    unittest.main()

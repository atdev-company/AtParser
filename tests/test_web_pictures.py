"""Pictures in list items and headings."""
from pathlib import Path
import tempfile
import unittest

import atparser
from test_second_look_flow import Views, figure, png
from atparser import figvlm
from atparser.convert import convert


def native(body):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / "a.html"
        path.write_text(f"<html><body>{body}</body></html>", encoding="utf-8")
        token = figvlm.media.set({})
        try:
            return atparser.to_markdown(str(path))
        finally:
            figvlm.media.reset(token)


class Places(unittest.TestCase):
    def order(self, out, *marks):
        places = [out.find(m) for m in marks]
        self.assertNotIn(-1, places, (marks, out))
        self.assertEqual(places, sorted(places), out)

    def test_list_items(self):
        out = native('<p>Start</p><ul><li>Open the lid <img src="1.png"></li><li>Close it<ul><li>twice <img src="2.png" alt="A hand"></li></ul></li></ul>'
                     '<ol><li><p>Turn</p><p><img src="3.png"></p></li><li><a href="x"><img src="4.png"></a></li></ol><p>End</p>')
        self.order(out, "Open the lid", '"1.png"', "Close it", "twice", '"2.png"', "Turn", '"3.png"', '"4.png"', "End")
        self.assertEqual(out.count("<figure"), 4)
        self.assertIn("A hand", out)

    def test_headings(self):
        out = native('<h1><a href="/"><img src="logo.png" alt="Harbour office"></a></h1><h2>Ships <img src="ship.png"></h2><p>Two ships.</p>')
        self.order(out, '"logo.png"', "Harbour office", "## Ships", '"ship.png"', "Two ships.")

    def test_a_table_in_an_item_keeps_its_pictures_once(self):
        out = native('<ul><li>Sizes <table><tr><td>S</td><td><img src="s.png"></td></tr></table></li><li>Colours</li></ul>')
        self.assertEqual(out.count('"s.png"'), 1)

    def test_such_pictures_are_read(self):
        with tempfile.TemporaryDirectory() as t:
            (Path(t) / "1.png").write_bytes(png())
            path = Path(t) / "a.html"
            path.write_text('<html><body><h1>Guide</h1><ul><li>Open the lid <img src="1.png"></li><li>Close it</li></ul></body></html>')
            convert(str(path), t + "/out", mode="image", model=Views(figure("Turn left"), "", ""), log=None)
            out = (Path(t) / "out/a.md").read_text()
        self.order(out, "Open the lid", "Turn left", "Close it")


if __name__ == "__main__":
    unittest.main()

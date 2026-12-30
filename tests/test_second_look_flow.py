"""Differing first and second readings."""
import io
from pathlib import Path
import random
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image, ImageDraw

from atparser.convert import convert
from atparser.mopd import MOPD, core, lettering, pose, printweb, salvage

PAGE, SHEET = (1000, 1414), (1273, 1800)
TEXT = "# Report\n\nFirst paragraph.\n\n![source](a.png)\n\nLast paragraph.\n"
SEEN = "# Report\n\nFirst paragraph.\n\n%s\n\nLast paragraph."


def figure(*lines, kind="map"):
    return f'<figure data-type="{kind}">\n<picture_text>' + "\n".join(lines) + "</picture_text>\n</figure>"


def table(*rows):
    return "<table border=1>" + "".join("<tr>" + "".join(f"<td>{c}</td>" for c in r) + "</tr>" for r in rows) + "</table>"


def answer(raw, *faults, finish="stop", **more):
    return dict(raw=raw, finish=finish, ntok=1, violations=list(faults), **more)


class Views(MOPD):
    batch_size = 4

    def __init__(self, first, second, page):
        self.answers, self.seen = dict(first=first, second=second, page=page), []

    def read(self, images):
        out = []
        for im in images:
            kind = "page" if abs(im.width / im.height - PAGE[0] / PAGE[1]) < .0007 and im.size != SHEET else "second" if im.size == SHEET else "first"
            self.seen.append(kind)
            value = self.answers[kind]
            value = value(im) if callable(value) else value
            out.append(dict(value) if isinstance(value, dict) else answer(value))
        return out


def png(size=(300, 200), colour="white"):
    out = io.BytesIO()
    Image.new("RGB", size, colour).save(out, "PNG")
    return out.getvalue()


def run(text, pictures, model, mode="page_hybrid"):
    def pages(path, fmt, native, resolver, info, scratch=None):
        info["renderer"] = "logical"
        yield Image.new("RGB", PAGE, "white")
    with tempfile.TemporaryDirectory() as tmp, patch("atparser.mopd.render.pages", pages), patch.object(printweb, "pdfs", lambda *a, **k: []):
        root = Path(tmp)
        for name, raw in pictures.items():
            (root / name).write_bytes(raw)
        (root / "d.md").write_text(text)
        doc, _, _ = convert(str(root / "d.md"), str(root / "out"), mode=mode, model=model, log=None)
        return (root / "out/d.md").read_text(), doc["mopd"]


class Numbers(unittest.TestCase):
    def test_a_list_of_key_figures_in_both_modes(self):
        first = figure("Harbour at a glance", "- 94% On-time arrivals", "- 1,840 Staff", "- 126 Electric boats", kind="infographic")
        second = figure("Harbour at a glance", "- 94% On-time arrivals", "- 1,840 Staff", "- 126 Electric boats", "Source: harbour office", kind="infographic")
        for mode in ("image", "page_hybrid"):
            out, _ = run(TEXT, {"a.png": png()}, Views(first, second, SEEN % ""), mode)
            self.assertIn("<tr><td>On-time arrivals</td><td>94%</td></tr><tr><td>Staff</td><td>1,840</td></tr><tr><td>Electric boats</td><td>126</td></tr></table>", out, mode)
            self.assertEqual((out.count("Staff"), out.count("<table"), "Source: harbour office" in out), (2, 1, mode == "page_hybrid"), mode)

    def test_the_unit_of_the_axis_is_written_once(self):
        chart = lambda unit: (f'<figure data-type="chart">\n<picture_text>Output</picture_text>\n{table(("Plant", f"Plan ({unit})", f"Actual ({unit})"), ("North", 40, 38), ("South", 25, 31))}'
                              "\n<picture_description>North leads.</picture_description>\n</figure>")
        for mode in ("image", "page_hybrid"):
            out, _ = run(TEXT, {"a.png": png()}, Views(chart("t"), chart("l"), SEEN % ""), mode)
            self.assertIn("<picture_text>(t)</picture_text>\n" + table(("Plant", "Plan", "Actual"), ("North", 40, 38), ("South", 25, 31)), out, mode)
            self.assertNotIn("(l)", out)


class TwoLooks(unittest.TestCase):
    def test_words_of_the_recovered_reading_are_not_lost(self):
        lines = ["Main entrance", "Stairs to the cellar", "Emergency exit", "Fire extinguisher"]
        faulty = answer(figure(*lines)[:-len("</picture_text>\n</figure>")], "unclosed:<figure>")
        for second in (figure("Main entrance"), '<figure data-type="natural_image">\n<picture_description>A plan.</picture_description>\n</figure>'):
            for seen in ("\n\n".join(lines), figure(*lines), ""):
                out, _ = run(TEXT, {"a.png": png()}, Views(faulty, second, SEEN % seen))
                self.assertEqual([v for v in lines if v not in out], [])

    def test_a_shorter_second_look_does_not_undo_the_page(self):
        rows = [("Name", "Room"), ("Miller", "101"), ("Garcia", "102"), ("Novak", "103"), ("Okafor", "104")]
        form = lambda n: "# Staff list\n\n" + table(*rows[:n])
        first = lambda im: answer(form(5) + "\n\n</table>", "unopened:</table>") if im.width * 2 == im.height * 3 else figure("Lobby", "Stairs")
        second = lambda im: form(4) if im.getpixel((636, 300)) == (255, 255, 255) else figure("Lobby", "Stairs", "Emergency exit")
        out, info = run(TEXT + "\n![plan](b.png)\n", {"a.png": png(), "b.png": png((320, 180), "lightblue")}, Views(first, second, SEEN % ""))
        self.assertIn("Okafor", out)
        self.assertIn("Emergency exit", out)
        self.assertEqual(info["picture_mode_pages"], [])

    def test_the_figures_inside_a_stand_in_reading_stay(self):
        form = "\n\n".join([figure("ACME Harbour Ltd", kind="logo"), "# Application form", table(("Name", "Miller"), ("City", "Hamburg"), ("Order", "4711")),
                            "Please send the form back to us within ten days.", figure("J. Novak", kind="signature"), "Hamburg, 3 May"])
        out, _ = run(TEXT, {"a.png": png((300, 420))}, Views(answer("cut", finish="length"), form, SEEN % ""))
        self.assertIn("J. Novak", out)

    def test_one_second_look_for_a_picture(self):
        model = Views(answer(figure("Lobby")[:-9], "unclosed:<figure>"), answer("<picture_text>Lobby", "unclosed:<picture_text>"), SEEN % "")
        run(TEXT, {"a.png": png()}, model)
        self.assertEqual(model.seen.count("second"), 1)

    def test_a_reading_without_an_end_does_not_come_back_through_the_rescue(self):
        loop = "# Price list\n\nCoffee 3.00\n\nTea 2.50\n\n" + "Total 5.50\n" * 60
        rescued = answer("", finish="stop_rescued", initial=answer(loop, finish="length"))
        self.assertNotIn("Coffee", run(TEXT, {"a.png": png()}, Views(rescued, "", ""), "image")[0])

    def test_a_faulty_poster_keeps_its_words(self):
        rnd = random.Random(3)
        im = Image.new("RGB", (600, 800), (230, 60, 40))
        for _ in range(60):
            x, y = rnd.randrange(600), rnd.randrange(800)
            ImageDraw.Draw(im).ellipse((x, y, x + 90, y + 60), fill=tuple(rnd.randrange(256) for _ in range(3)))
        raw = io.BytesIO()
        im.save(raw, "PNG")
        poster = ("# Summer festival\n\n## Open air concert\n\nThe town invites all people of the region to a long evening with music at the old harbour.\n\n"
                  "- Music from six bands\n- Food from the region\n\n## Programme\n\n1. Opening by the mayor at six\n2. First band at seven\n3. Fireworks at eleven\n\n"
                  '<figure data-type="natural_image">\n<picture_text>Main stage at the harbour\nTickets 12 euro%s\n<picture_description>A crowd.</picture_description>\n'
                  "</figure>\n\nDoors open at 18:00 and the last bus leaves at midnight.")
        self.assertTrue(pose.is_picture(core.blocks(poster % "</picture_text>"), im, []))
        out, _ = run(TEXT, {"a.png": raw.getvalue()}, Views(answer(poster % "", "mis_nested:</figure>"), "", SEEN % ""))
        for words in ("Main stage at the harbour", "Tickets 12 euro", "Doors open"):
            self.assertIn(words, out)


class Lettering(unittest.TestCase):
    OWN = '<figure data-src="a.png" data-type="map">\n%s\n<picture_description>A plan.</picture_description>\n</figure>'

    def more(self, own, second):
        return lettering.more(self.OWN % own, second, lettering.Body([]))

    def test_the_numbers_of_a_list_are_printed(self):
        out = self.more("<picture_text>How to apply</picture_text>", "1. take a number\n2. wait for the call")
        self.assertIn("1. take a number\n2. wait for the call", out)

    def test_code_is_no_lettering(self):
        own = self.OWN % "<picture_text>Terminal window</picture_text>"
        self.assertEqual(self.more("<picture_text>Terminal window</picture_text>", "```html\n<html><body>Total</body></html>\n```"), own)

    def test_new_lettering_stands_behind_the_whole_table(self):
        for cell in (table(("Beta",)), figure("ACME", kind="logo")):
            out = self.more(f"<table border=1><tr><td>Alpha{cell}</td><td>Gamma</td></tr></table>", figure("Harbour"))
            self.assertGreater(out.index("Harbour"), out.index("Gamma"))
            self.assertLess(out.index("Harbour"), out.index("A plan."))


class Framed(unittest.TestCase):
    def test_a_printed_table_with_a_stamp_stays_a_table(self):
        out = salvage.repair("<table><tr><td><picture_text>SEAL</picture_text>Norvik</td><td>1</td></tr></table>\n<picture_text>Approved</picture_text>")
        self.assertRegex(out, r"(?s)</figure>Norvik</td><td>1</td></tr></table>.*Approved")

    def test_a_table_in_a_cell_is_no_chart(self):
        out = salvage.repair("<table><tr><td>Outer<table><tr><td>1</td></tr></table>\n<picture_text>SEAL</picture_text></td><td>x</td></tr></table>")
        self.assertIn("<table><tr><td>Outer<table><tr><td>1</td></tr></table>", out)
        self.assertTrue(out.endswith("</figure></td><td>x</td></tr></table>"))

    def test_running_time(self):
        import time
        start = time.monotonic()
        salvage.repair("<table>" + "<tr><td>1\n" * 6000 + "</table>")
        salvage.repair("<picture_text>A</picture_text>" + " " * 30000 + "x")
        self.assertLess(time.monotonic() - start, 1)


if __name__ == "__main__":
    unittest.main()

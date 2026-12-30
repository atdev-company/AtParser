"""Lost or shrunk pictures."""
from io import BytesIO
from pathlib import Path
import random
import tempfile
import unittest

from PIL import Image, ImageDraw

from atparser.mopd import relayout


def picture(seed, size=(900, 600)):
    rng = random.Random(seed)
    im = Image.new("RGB", size, "white")
    draw = ImageDraw.Draw(im)
    for _ in range(25):
        x, y = rng.randrange(size[0]), rng.randrange(size[1])
        draw.rectangle((x, y, x + rng.randrange(40, 300), y + rng.randrange(40, 200)), fill=rng.choice(["black", "red", "navy"]))
    return im


def slot(src):
    return f'<figure data-kind="image" data-src="{src}"></figure>'


def printed(text, desc=""):
    return f'<figure data-type="other"><picture_text>{text}</picture_text>{desc}</figure>'


def one_page(shown):
    objects = [b"<</Type/Catalog/Pages 2 0 R>>", b"<</Type/Pages/Kids[3 0 R]/Count 1>>", b"", b""]
    names, draw = b"", b""
    for i, (im, inches) in enumerate(shown):
        raw = BytesIO()
        im.save(raw, "JPEG", quality=95)
        names += b"/I%d %d 0 R" % (i, len(objects) + 1)
        draw += b"q %f 0 0 %f 20 20 cm /I%d Do Q " % (inches * 72, inches * 72 * im.height / im.width, i)
        objects.append(b"<</Type/XObject/Subtype/Image/Width %d/Height %d/ColorSpace/DeviceRGB/BitsPerComponent 8"
                       b"/Filter/DCTDecode/Length %d>>stream\n%s\nendstream" % (*im.size, len(raw.getvalue()), raw.getvalue()))
    objects[2] = b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 720 504]/Contents 4 0 R/Resources<</XObject<<%s>>>>>>" % names
    objects[3] = b"<</Length %d>>stream\n%s\nendstream" % (len(draw), draw)
    out, offsets = b"%PDF-1.4\n", []
    for n, body in enumerate(objects, 1):
        offsets.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (n, body)
    xref = len(out)
    out += b"xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1) + b"".join(b"%010d 00000 n \n" % o for o in offsets)
    return out + b"trailer<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF" % (len(objects) + 1, xref)


class Affected(unittest.TestCase):
    def run_one(self, shown):
        with tempfile.TemporaryDirectory() as tmp:
            pdf = Path(tmp) / "a.pdf"
            pdf.write_bytes(one_page(shown))
            store = {"a": picture(1)}

            def resolver(attrs, n):
                f = Path(tmp) / "native.png"
                store["a"].save(f)
                return f.read_bytes()
            return relayout.affected(["Body\n\n" + slot("a")], resolver, pdf, 1800)

    def test_missing_shrunk_and_readable(self):
        self.assertEqual(self.run_one([(picture(2), 6)]), {1: {"a"}})
        self.assertEqual(self.run_one([(picture(1), 1)]), {1: {"a"}})
        self.assertEqual(self.run_one([(picture(1), 6)]), {})


class Attach(unittest.TestCase):
    def test_reading_order_links_each_picture(self):
        pages = ["Intro\n\n" + slot("a") + "\n\nMiddle\n\n" + slot("b")]
        done = relayout.attach(pages, dict(page=1, drawn=["a", "b"]),
                               printed("First words") + "\n\nMiddle\n\n" + printed("Second words"), {"a", "b"})
        self.assertEqual(done, 2)
        self.assertLess(pages[0].index("First words"), pages[0].index("Middle"))
        self.assertGreater(pages[0].index("Second words"), pages[0].index("Middle"))

    def test_uneven_count_is_not_guessed(self):
        pages = [slot("a") + "\n\n" + slot("b")]
        before = list(pages)
        self.assertEqual(relayout.attach(pages, dict(page=1, drawn=["a", "b"]), printed("Words here"), {"a", "b"}), 0)
        self.assertEqual(pages, before)

    def test_description_stays_with_its_picture(self):
        note = "<picture_description>A harbour at dusk</picture_description>"
        for page in (slot("a"), slot("a") + "\n\nKnown words here", '<figure data-kind="image" data-src="a" data-type="other">'
                     "<picture_text>Known words here</picture_text></figure>"):
            pages = [page]
            relayout.attach(pages, dict(page=1, drawn=["a"]), printed("Known words here", note), {"a"})
            self.assertEqual(pages[0].count("A harbour at dusk"), 1)
            self.assertEqual(pages[0].count("<figure"), 1)
            self.assertEqual(pages[0].count("Known words here"), 1)

    def test_description_of_the_larger_view_replaces_the_first(self):
        pages = ['<figure data-kind="image" data-src="a" data-type="photo"><picture_text>Known words here</picture_text>'
                 "<picture_description>Something small</picture_description></figure>"]
        relayout.attach(pages, dict(page=1, drawn=["a"]), printed(
            "Known words here", "<picture_description>A harbour at dusk</picture_description>"), {"a"})
        self.assertNotIn("Something small", pages[0])
        self.assertEqual(pages[0].count("A harbour at dusk"), 1)
        self.assertEqual(pages[0].count("Known words here"), 1)

    def test_body_text_cut_by_a_tile_never_enters_the_picture(self):
        native = ("The service starts on Friday morning in the main hall.\n\n"
                  "Parents can ask the office for a place on Thursday afternoon.\n\n" + slot("a"))
        pages = [native]
        text = ("The service starts on Friday mor\n\nParents can ask the office in the main hall.\n\n"
                + printed("Poster headline nobody typed\nask the office for a place on Thurs"))
        self.assertEqual(relayout.attach(pages, dict(page=1, drawn=["a"]), text, {"a"}, native), 1)
        self.assertEqual(pages[0].count("Poster headline nobody typed"), 1)
        self.assertEqual(pages[0].count("main hall"), 1)
        self.assertEqual(pages[0].count("ask the office"), 1)

    def test_words_already_on_the_page_are_not_repeated(self):
        pages = [slot("a") + "\n\n" + printed("Known words here")]
        relayout.attach(pages, dict(page=1, drawn=["a"]), printed("Known words here"), {"a"})
        self.assertEqual(pages[0].count("Known words here"), 1)

    def test_screenshot_read_as_ordinary_blocks(self):
        native = "# Report title\n\nNative paragraph text\n\n" + slot("a")
        pages = [native]
        text = ("# Report title\n\nNative paragraph text\n\n## Window heading\n\nMenu entry one\n\n"
                "<table><tr><td>Cell left</td><td>194</td></tr></table>\n\n" + printed("Status bar"))
        self.assertEqual(relayout.attach(pages, dict(page=1, drawn=["a"]), text, {"a"}, native), 1)
        for word in ("Window heading", "Menu entry one", "Cell left", "194", "Status bar", "Native paragraph text"):
            self.assertEqual(pages[0].count(word), 1, word)
        self.assertEqual(pages[0].count("<figure"), 1)

    def test_native_text_never_enters_the_picture(self):
        native = "Only native words here\n\n" + slot("a")
        pages = [native]
        self.assertEqual(relayout.attach(pages, dict(page=1, drawn=["a"]), "Only native words here", {"a"}, native), 0)
        self.assertEqual(pages, [native])

    def test_a_picture_beside_an_affected_one_is_used_too(self):
        pages = [slot("a") + "\n\n" + slot("b")]
        relayout.attach(pages, dict(page=1, drawn=["a", "b"]), printed("One two") + "\n\n" + printed("Three four"), {"b"})
        self.assertLess(pages[0].index("One two"), pages[0].index("Three four"))


if __name__ == "__main__":
    unittest.main()

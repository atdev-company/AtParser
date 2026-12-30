"""Drawn pictures of web pages."""
import io
import re
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest import mock

from lxml import html as LH
from PIL import Image

from atparser import figvlm, svgpic
from atparser.convert import _native
from atparser.mopd import MOPD, finish, lettering, pipeline, printweb, render

FLOW = ('<svg width="300" height="120" viewBox="0 0 300 120"><title>Order flow</title><defs><marker id="a"><text>no</text></marker></defs>'
        '<rect x="5" y="40" width="90" height="40" fill="#fff" stroke="#000"/><text x="50" y="65">Order placed</text>'
        '<rect x="200" y="40" width="90" height="40" fill="#fff" stroke="#000"/><text x="245" y="58">Parcel<tspan x="245" dy="14">handed over</tspan></text>'
        '<text x="10" y="20">Jan<tspan x="90">Feb</tspan></text><text style="display:none">secret</text></svg>')
LABELS = ["Order placed", "Parcel handed over", "Jan", "Feb"]
PAGE = "<html><head><title>T</title><style>%s</style></head><body><h1>Delivery</h1><p>First paragraph of the page, long enough to be its content.</p>%s<p>Last paragraph of the page, long enough as well.</p></body></html>"


def png(size=(200, 120)):
    out = io.BytesIO()
    Image.new("RGB", size, "white").save(out, "PNG")
    return out.getvalue()


def parse(body, css="", read=True, fmt="html"):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / f"p.{fmt}"
        if fmt == "epub":
            with zipfile.ZipFile(path, "w") as z:
                z.writestr("META-INF/container.xml", '<container xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="E/c.opf"/></rootfiles></container>')
                z.writestr("E/c.opf", '<package xmlns="http://www.idpf.org/2007/opf"><metadata/><manifest><item id="a" href="t/a.xhtml" media-type="application/xhtml+xml"/></manifest>'
                           '<spine><itemref idref="a"/></spine></package>')
                z.writestr("E/t/a.xhtml", '<?xml version="1.0"?>' + PAGE % (css, body))
        else:
            path.write_text(PAGE % (css, body), encoding="utf-8")
        token = figvlm.media.set({} if read else None)
        try:
            _native(str(path), t, str(Path(t) / "marked"), fmt, {}, None, None, False)
            md = (Path(t) / "p.md").read_text(encoding="utf-8")
            return re.sub(r"\n{3,}", "\n\n", md.split("its content.")[1].split("Last paragraph")[0]).strip(), dict(figvlm.media.get() or {})
        finally:
            figvlm.media.reset(token)


def sources(md):
    return re.findall(r'data-src="([^"]*)"', md)


class Drawings(unittest.TestCase):
    def test_a_drawing_is_a_picture_with_its_letters(self):
        for fmt in ("html", "epub"):
            md, media = parse(FLOW, fmt=fmt)
            self.assertEqual(md, '<figure data-kind="image" data-src="svg:1">Order flow</figure>')
            self.assertEqual((media["svg:1"]["lines"], media["svg:1"]["size"]), (LABELS, (300, 120)))

    def test_the_parser_alone_goes_on_without_it(self):
        self.assertEqual(parse(f"{FLOW}<ul><li>One<p><img src='a.png'></p></li></ul><div style='background:url(b.png);height:200px'></div>", read=False),
                         ('- One\n\n<figure data-kind="image" data-src="a.png"></figure>', {}))

    def test_every_drawing_has_its_own_number_and_a_copy_has_the_same(self):
        md, media = parse(f"{FLOW}<p>Between them.</p>{FLOW.replace('Jan', 'May')}<p>Again.</p>{FLOW}")
        self.assertEqual((sources(md), len(media)), (["svg:1", "svg:2", "svg:1"], 2))

    def test_icons_and_shapes_without_words_are_no_pictures(self):
        for body in ('<svg width="24" height="24"><text>99</text></svg>', '<svg width="400" height="200"><rect width="90" height="40"/></svg>', FLOW.replace("<svg ", '<svg style="display:none" ')):
            self.assertEqual(parse(body), ("", {}))

    def test_a_cover_page_shows_a_file(self):
        self.assertEqual(sources(parse('<svg viewBox="0 0 600 800"><image width="600" height="800" xlink:href="../i/cover.jpg"/></svg>', fmt="epub")[0]), ["E/i/cover.jpg"])

    def test_size(self):
        size = lambda attributes: svgpic.entry(svgpic.LH.fragment_fromstring(f"<svg {attributes}><text>x</text></svg>"))["size"]
        self.assertEqual(size('width="3in" height="96"'), (288, 96))
        self.assertEqual(size('width="100%" viewBox="0 0 800 400"'), (800, 400))
        self.assertEqual(size('style="width:400px" viewBox="0 0 800 400"'), (400, 200))
        self.assertEqual(size('viewBox="0 0 10 5"'), (600, 300))
        self.assertEqual(size(""), (300, 150))


class OtherPictures(unittest.TestCase):
    def test_a_box_that_only_shows_a_background(self):
        self.assertEqual(sources(parse("<div role='img' aria-label='Plan' style=\"width:560px;height:383px;background:#fff url('f/plan 1.png') center/cover no-repeat\"></div>")[0]), ["f/plan 1.png"])
        self.assertEqual(sources(parse('<div class="wide photo"></div>', "p{margin:0} .top .photo, #x{background-image:url(photo.jpg)} .photo{height:20em}")[0]), ["photo.jpg"])

    def test_decoration_is_no_picture(self):
        for body in ('<div style="background:url(a.png);height:300px">Words over the picture</div>', '<div style="background:url(https://example.org/a.png);height:300px"></div>',
                     '<div style="background:url(sprite.png) -20px 0;width:60px;height:60px"></div>', '<div style="background:url(line.png);height:4px"></div>', '<div style="background:url(a.png)"></div>'):
            self.assertEqual(sources(parse(body)[0]), [])

    def test_a_file_shown_by_an_object(self):
        self.assertEqual(sources(parse('<object data="flow.svg" type="image/svg+xml">not shown</object><object data="a.pdf"></object><embed src="map.svg">')[0]), ["flow.svg", "map.svg"])

    def test_pictures_in_the_steps_of_a_list(self):
        md, _ = parse('<ol><li><p>Open the lid.</p><p><img src="lid.png"></p><p>It clicks.</p></li><li>Turn the key. <img src="key.png"><ul><li>Left<div><img src="left.png"></div></li></ul></li>'
                      '<li><figure><img src="end.png"><figcaption>The end</figcaption></figure></li></ol>')
        order = [md.index(v) for v in ("1. Open the lid.", "lid.png", "It clicks.", "2. Turn the key.", "key.png", "- Left", "left.png", "end.png", "The end")]
        self.assertEqual(order, sorted(order))
        self.assertEqual(len(sources(md)), 4)

    def test_an_icon_is_part_of_its_line(self):
        self.assertEqual(parse('<ul><li><img src="dot.png" width="16" height="16"> One</li><li style="x"><img src="dot.png" style="width:1em"> Two</li></ul>')[0], "- One\n- Two")

    def test_pictures_in_a_heading(self):
        self.assertEqual(sources(parse('<h2>Parts <img src="parts.png"></h2><h2><img src="tools.png" alt="Tools"></h2>')[0]), ["parts.png", "tools.png"])

    def test_a_figure_with_several_pictures_or_words(self):
        md, _ = parse('<figure><figure><img src="a.png"><figcaption>Before</figcaption></figure><figure><img src="b.png"><figcaption>After</figcaption></figure><figcaption>Both</figcaption></figure>')
        order = [md.index(v) for v in ("a.png", "Before", "b.png", "After", "Both")]
        self.assertEqual(order, sorted(order))
        self.assertEqual(sources(parse('<figure><img src="a.png"><img src="b.png"></figure>')[0]), ["a.png", "b.png"])
        self.assertTrue(parse('<figure><img src="a.png"><p>Figure 3. Growth</p></figure>')[0].endswith("</figure>\n\nFigure 3. Growth"))


def tag(inner="", kind="chart"):
    return f'<figure data-kind="image" data-src="svg:1" data-type="{kind}">\n{inner}\n</figure>'


class ExactLetters(unittest.TestCase):
    def test_a_misread_label_gets_its_own_spelling(self):
        read = tag("<picture_text>圖書館利用狀況</picture_text>\n<table><tr><td>圖書館利用狀況</td><td>19</td></tr></table>\n<picture_description>圖書館利用狀況</picture_description>")
        self.assertEqual(lettering.exact(read, ["図書館利用状況", "19"]), read.replace("圖書館利用狀況", "図書館利用状況"))
        self.assertIn("- Marketing 55\n", lettering.exact(tag("<picture_text>- Marketjng 55\n- Sales 32</picture_text>"), ["55", "Marketing", "32", "Sales"]))

    def test_what_the_reading_has_is_not_repeated(self):
        for inner in ("<picture_text>- Sales 54\n- Costs 1,200 won</picture_text>", "<table><tr><th>Sales</th><td>54</td></tr><tr><th>Costs</th><td>1,200</td></tr></table>"):
            self.assertEqual(lettering.exact(tag(inner), ["Sales", "54", "Costs", "1,200", "1,200"]), tag(inner))

    def test_missing_labels_are_added_numbers_in_one_line(self):
        value = lettering.exact(tag("<picture_text>Sales</picture_text>\n<picture_description>A chart.</picture_description>"), ["0", "50", "100", "Sales", "R&D"])
        self.assertEqual(value, tag("<picture_text>Sales</picture_text>\n<picture_text>R&amp;D\n0 50 100</picture_text>\n<picture_description>A chart.</picture_description>"))

    def test_numbers_and_tags_are_never_rewritten(self):
        read = tag("<table border=1><tr><td>Table saw</td><td>45.2</td></tr></table>")
        value = lettering.exact(read, ["45", "Tables", "Table saw"])
        self.assertIn("<td>45.2</td></tr></table>", value)
        self.assertIn("<table border=1>", value)

    def test_a_drawing_without_a_reading_has_its_labels(self):
        self.assertEqual(lettering.exact('<figure data-kind="image" data-src="svg:1"></figure>', ["Sales", "< 54"]),
                         '<figure data-kind="image" data-src="svg:1" data-type="other">\n<picture_text>Sales\n&lt; 54</picture_text>\n</figure>')
        self.assertIn("<picture_text>Sales</picture_text>", lettering.exact(tag("<picture_description>A chart.</picture_description>"), ["Sales"]))
        self.assertEqual(lettering.exact(tag(), []), tag())


def placed(text, left, top, style="", tag="div"):
    return f'<{tag} style="position:absolute;left:{left}px;top:{top}px;{style}">{text}</{tag}>'


BARS = "".join(placed("", 40 + 90 * k, 200 - v, f"width:46px;height:{v}px;background:#2a9d8f") + placed(v, 40 + 90 * k, 180 - v) + placed(n, 36 + 90 * k, 204) for k, (n, v) in enumerate((("North", 66), ("South", 50), ("West", 81))))
CHART = '<div style="position:relative;width:400px;height:250px">%s</div>' % (placed("Visits per hall", 10, 8) + BARS)


class Boxes(unittest.TestCase):
    def test_a_chart_of_boxes_is_a_picture(self):
        md, media = parse(CHART)
        self.assertRegex(md, r'^<figure data-kind="image" data-src="svg:1"></figure>$')
        self.assertEqual(media["svg:1"]["lines"], ["Visits per hall", "66", "North", "50", "South", "81", "West"])
        self.assertEqual(media["svg:1"]["size"], (400, 250))

    def test_it_keeps_its_caption(self):
        md, _ = parse(f"<figure>{CHART}<figcaption>Figure 1. Visits</figcaption></figure>")
        self.assertRegex(md, r'<figure data-kind="image" data-src="svg:1">[^<]*Figure 1\. Visits|svg:1"></figure>\s+Figure 1\. Visits')

    def test_the_parser_alone_keeps_the_words(self):
        md, _ = parse(CHART, read=False)
        self.assertNotIn("svg:", md)
        self.assertTrue(all(v in md for v in ("Visits per hall", "66", "North")))

    def test_what_is_no_drawing(self):
        box = '<div style="position:relative;width:600px;height:300px">%s</div>'
        line = "A page that a converter has placed line by line goes on like this for a while, and so on and on."
        for name, inner in (("text", "".join(placed(line, 40, 20 * k, "background:#eee;width:500px;height:18px") for k in range(6))),
                            ("nothing painted", "".join(placed(f"Line {k}", 40, 20 * k) for k in range(6))),
                            ("menu", "".join(placed(f'<a href="#{k}">Part {k}</a>', 100 * k, 10, "background:#eee;width:90px;height:30px") for k in range(6))),
                            ("one box in the flow", "<p>A sentence between them.</p>" + BARS)):
            with self.subTest(name):
                token = figvlm.media.set({})
                try:
                    svgpic.take(LH.fromstring(box % inner))
                    self.assertEqual(figvlm.media.get(), {})
                finally:
                    figvlm.media.reset(token)

    def test_a_grid_is_a_table(self):
        md, _ = parse('<div style="position:relative;width:400px;height:200px">%s</div>' % "".join(
            placed(t, 10 + 100 * c, 10 + 40 * r, "width:90px;height:30px;background:#eee;border:1px solid #000") for r, row in enumerate((("Hall", "2023"), ("North", "66"), ("South", "50"))) for c, t in enumerate(row)))
        self.assertIn("<table>", md)
        self.assertNotIn("svg:", md)


class Reader(MOPD):
    batch_size = 4

    def __init__(self, raw):
        self.raw, self.seen = raw, []

    def close(self):
        pass

    def read(self, images):
        self.seen += [im.size for im in images]
        return [dict(raw=self.raw, finish="stop", ntok=1, violations=[]) for _ in images]


class InTheDocument(unittest.TestCase):
    def convert(self, body, raw, drawn=png(), files=()):
        with tempfile.TemporaryDirectory() as t, mock.patch.object(printweb, "drawings", side_effect=lambda entries: [drawn for _ in entries]) as draw:
            path = Path(t) / "p.html"
            path.write_text(PAGE % ("", body), encoding="utf-8")
            for name, data in files:
                (Path(t) / name).write_bytes(data)
            reader = Reader(raw)
            pages = pipeline.convert_with_ocr(path, Path(t) / "out", None, "html", {}, None, None, "image", reader)[1]
            return "\n\n".join(p for _, p in pages), reader, draw

    def test_read_and_completed(self):
        md, reader, draw = self.convert(FLOW, "<figure data-type=\"flow_chart\"><picture_text>Order placed\nParcel handed ovcr</picture_text><picture_description>Two steps.</picture_description></figure>")
        self.assertIn("<picture_text>Order placed\nParcel handed over</picture_text>\n<picture_text>Jan\nFeb</picture_text>\n<picture_description>Two steps.", md)
        self.assertEqual((len(reader.seen), draw.call_count), (1, 1))

    def test_nobody_can_draw_it(self):
        md, reader, _ = self.convert(FLOW, "", None)
        self.assertIn("<picture_text>" + "\n".join(LABELS) + "</picture_text>", md)
        self.assertEqual(reader.seen, [])

    def test_an_svg_file_is_drawn_too(self):
        md, reader, draw = self.convert('<p><img src="flow.svg"></p>', "Order placed", files=[("flow.svg", b'<?xml version="1.0"?>\n<!-- made by hand -->' + FLOW.replace("<svg ", '<svg xmlns="http://www.w3.org/2000/svg" ').encode())])
        self.assertIn("Parcel handed over", md)
        self.assertEqual(draw.call_args[0][0][0]["size"], (300, 120))

    def test_the_files_that_a_drawing_shows_go_with_it(self):
        _, _, draw = self.convert(FLOW.replace("</svg>", '<image href="map.png" width="50" height="50"/><image href="gone.png"/></svg>'), "Order placed", files=[("map.png", png())])
        markup = draw.call_args[0][0][0]["svg"]
        self.assertIn('<image href="data:image/png;base64,iVBOR', markup)
        self.assertIn('href="gone.png"', markup)


@unittest.skipUnless(printweb.chrome(), "no Chromium installed")
class Browser(unittest.TestCase):
    def test_drawings_of_different_size(self):
        small = svgpic.of_file(b'<svg width="200" height="100"><rect width="200" height="100" fill="#f00"/><text x="9" y="30">Red</text></svg>')
        large = svgpic.of_file(b'<svg width="1000" height="1500"><rect width="1000" height="1500" fill="#00f"/><text x="9" y="30">Blue</text></svg>')
        images = [render.rgb(raw) for raw in printweb.drawings([small, large, small])]
        self.assertEqual([im.size for im in images], [(900, 450), (1200, 1800), (900, 450)])
        for im, colour in zip(images, ((255, 0, 0), (0, 0, 255), (255, 0, 0))):
            for x, y in ((.02, .97), (.97, .97), (.97, .03)):
                self.assertEqual(im.getpixel((int(im.width * x), int(im.height * y))), colour)

    def test_nothing_to_draw(self):
        self.assertEqual(printweb.drawings([]), [])


class ItemMarks(unittest.TestCase):
    def test_the_same_small_picture_behind_items_is_their_bullet(self):
        dot, photo = png((40, 40)), png((400, 300))
        resolver = lambda attrs, n: dot if "dot" in attrs else photo
        fig = '<figure data-kind="image" data-src="%s.png" data-type="icon">\n<picture_description>A dot</picture_description>\n</figure>'
        run = lambda page: finish.picture_bullets([page], resolver)[0]
        self.assertEqual(run(f"Text.\n\n- One\n\n{fig % 'dot'}\n\n- Two\n\n{fig % 'dot'}\n\n  - Three\n\n{fig % 'dot'}\n\nEnd."), "Text.\n\n- One\n- Two\n  - Three\n\nEnd.")
        for page in (f"- One\n\n{fig % 'dot'}\n\n- Two", f"- One\n\n{fig % 'photo'}\n\n- Two\n\n{fig % 'photo'}"):
            self.assertEqual(run(page), page)


if __name__ == "__main__":
    unittest.main()

"""Mode boundaries without a model."""
from email.message import EmailMessage
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from PIL import Image

import atparser
from atparser.convert import convert
from atparser.mopd import MOPD, core, evidence
from atparser.mopd.pipeline import merge
from atparser.mopd.render import Resolver
from atparser.mopd.standard import normalize


class Stub(MOPD):
    batch_size = 2

    def __init__(self, text="Printed text", **kwargs):
        self.log = []
        self.answer = dict(dict(raw=text, ntok=8, finish="stop", violations=[]), **kwargs)

    def read(self, images):
        self.log.append(len(images))
        return [self.answer.copy() for _ in images]


class Modes(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)
        self.png = self.root / "a.png"
        self.src = self.root / "report.md"
        Image.new("RGB", (50, 10), "white").save(self.png)
        self.src.write_text("# Example\n\n![source](a.png)\n\nLast paragraph\n")

    def test_default_native_ignores_stale_environments(self):
        with patch.dict(os.environ, ATPARSER_FIGVLM="invalid", ATPARSER_USE_VLM="1"):
            with patch.object(MOPD, "read", side_effect=AssertionError):
                self.assertIn("<figure", atparser.to_markdown(str(self.png)))
                self.assertIn("Last paragraph", atparser.to_markdown(str(self.src)))

    def test_json_and_markdown(self):
        model = Stub('<figure data-type="chart"><picture_text>Revenue</picture_text>'
                     '<picture_description>Line graph</picture_description></figure>')
        out = self.root / "out"
        doc, pages, stats = convert(self.src, out, out / "per.md", mode="image", model=model, log=None)
        self.assertEqual(model.log, [1])
        self.assertEqual(stats["accepted"], 1)
        self.assertEqual(doc["mopd"]["pages"], [v for _, v in pages])
        self.assertEqual(doc["mopd"], json.loads((out / "report.json").read_bytes())["mopd"])
        text = (out / "report.md").read_text()
        self.assertEqual(text, atparser.to_markdown(self.src, mode="image", model=model))
        self.assertIn("<!-- page 1 -->", (out / "per.md").read_text())
        self.assertIn('data-src="a.png"', text)
        self.assertIn('<picture_description>Line graph</picture_description>', text)
        self.assertEqual(text.count("Revenue"), 1)
        self.assertLess(text.index("Revenue"), text.index("Last paragraph"))

    def test_rejected_readings(self):
        for model in (Stub("cut", finish="length"), Stub('<img src="file:///a.png">', violations=["nest"]),
                      Stub('<img src="file:///a.png">'), Stub("")):
            doc, _, stats = convert(str(self.src), self.root / "out", mode="image", model=model, log=None)
            self.assertEqual(stats["accepted"], 0)
            self.assertEqual((self.root / "out/report.md").read_text(), atparser.to_markdown(str(self.src)))
            self.assertEqual(doc["mopd"]["readings"][0]["raw"], model.answer["raw"])
            self.assertTrue(stats["mopd_warnings"])

    def test_a_complete_reading_with_wrong_tags_is_recovered(self):
        model = Stub('<figure data-type="map"><picture_text>Lobby', violations=["unclosed:<figure>"])
        _, _, stats = convert(str(self.src), self.root / "out", mode="image", model=model, log=None)
        self.assertEqual(stats["accepted"], 1)
        self.assertIn("<picture_text>Lobby</picture_text>", (self.root / "out/report.md").read_text())
        self.assertTrue(stats["mopd_warnings"])

    def test_image_mode_never_renders_document(self):
        for n in range(3):
            Image.new("RGB", (50 + n, 10), "white").save(self.root / f"{n}.png")
        self.src.write_text("# Source\n\n![one](0.png)\n\n![two](1.png)\n\n![three](2.png)\n")
        model = Stub()
        with patch("atparser.mopd.render.pages", side_effect=AssertionError):
            md = atparser.to_markdown(str(self.src), mode="image", model=model)
        self.assertEqual(model.log, [2, 1])
        self.assertEqual(md.count("Printed text"), 3)

    def test_the_results_of_a_link_have_its_name(self):
        (self.root / "store").mkdir()
        (self.root / "store/7f3a").write_text("# Source\n\nWords\n")
        (self.root / "link.md").symlink_to(self.root / "store/7f3a")
        for mode in ("parser", "image", "page_hybrid"):
            out = self.root / mode
            convert(str(self.root / "link.md"), str(out), mode=mode, model=None if mode == "parser" else Stub("Words"), log=None)
            self.assertEqual(sorted(p.name for p in out.iterdir()), ["link.json", "link.md"])

    def test_a_picture_shown_in_a_mail_and_attached_to_it_is_written_once(self):
        mail = EmailMessage()
        mail["Subject"], mail["From"], mail["To"] = "Plan", "a@example.com", "b@example.com"
        mail.set_content("The plan of the harbour.")
        mail.add_alternative('<p>The plan of the harbour.</p><img src="cid:p1">', subtype="html")
        mail.get_payload()[-1].add_related(self.png.read_bytes(), "image", "png", cid="<p1>", filename="plan.png")
        mail.add_attachment(self.png.read_bytes(), maintype="image", subtype="png", filename="plan.png")
        (self.root / "plan.eml").write_bytes(bytes(mail))
        for mode in ("image", "page_hybrid"):
            md = atparser.to_markdown(str(self.root / "plan.eml"), mode=mode, model=Stub('<figure data-type="map"><picture_text>Lobby</picture_text></figure>'))
            self.assertEqual((md.count("Lobby"), md.count("<figure")), (1, 1), mode)
            self.assertIn("## \ucca8\ubd80: plan.png", md)

    def test_alias_and_raster(self):
        model = Stub("## Label")
        self.assertEqual(atparser.to_markdown(str(self.png), mode="image", model=model).strip(), "## Label")
        self.assertEqual(atparser.to_markdown(str(self.png), use_vlm=True, model=model).strip(), "## Label")
        self.assertRaises(ValueError, atparser.to_markdown, str(self.png), mode="ocr")
        self.assertRaises(ValueError, MOPD, str(self.root))

    def test_tiff_frames_and_page_numbers(self):
        tif = self.root / "two.tiff"
        imgs = [Image.new("RGB", (30, 20), c) for c in ("red", "blue")]
        imgs[0].save(tif, save_all=True, append_images=imgs[1:])
        doc, pages, _ = convert(str(tif), self.root / "out", mode="page_hybrid", model=Stub(), log=None)
        self.assertEqual([p for p, _ in pages], [1, 2])
        self.assertEqual([r["page"] for r in doc["mopd"]["readings"]], [1, 2])

    def test_local_image_boundary(self):
        nested = self.root / "nested"
        nested.mkdir()
        (nested / "img.png").symlink_to(self.png)
        resolver = Resolver(nested / "local.html", "html")
        for addr in ("../a.png", "img.png", "file:///a.png", "https://invalid/a.png", "//host/a.png"):
            self.assertIsNone(resolver(f'<figure data-src="{addr}"></figure>', 1))

    def test_pdf_scan_is_not_a_figure_slot(self):
        page = '<figure data-ocr="needed" data-kind="image"></figure>'
        self.assertEqual(merge("pdf", [page], [""])[0], page)
        self.assertEqual(merge("pdf", [page], ["# Result"])[0], "# Result")

    def test_margins_do_not_eat_titles_or_numeric_sentences(self):
        page = "# Title\n\nParagraph\n\nFor the year 2023\n\n<page_number>7</page_number>"
        self.assertEqual(merge("pdf", [""], [page]), [page])

    def test_code_extraction_is_idempotent(self):
        fig = ('<figure data-type="infographic"><picture_text>App\nA 3\nB 2\nsettings.toml\n'
               'timeout = 32</picture_text></figure>')
        text = normalize(fig)
        self.assertIn('data-type="screenshot_from_computer"', text)
        self.assertEqual(text.count("timeout = 32"), 1)
        self.assertEqual(text, normalize(text))
        self.assertEqual(normalize(fig.replace("settings.toml", "Notes")), fig.replace("settings.toml", "Notes"))

    def test_joined_header_and_filename_only_alt(self):
        src = '# Design\n\nVersion 2\n\n<figure data-src="images/image2.jpg">image2.jpg</figure>'
        text, = merge("pptx", [src], ["Design Version 2\n\n## Column 8"])
        self.assertEqual(text.count("Version 2"), 1)
        self.assertIn('data-alt="image2.jpg"', text)
        self.assertIn("<picture_text>Column 8</picture_text>", text)
        self.assertNotIn("<picture_text>image2.jpg", text)

    def test_printed_worksheet_columns(self):
        grid = ('<table><tr><td>Site</td><td>Weight</td></tr>'
                '<tr><td>Delta</td><td>24.5</td></tr></table>')
        page = grid + '\n\n<figure data-kind="image" data-src="xl/media/x.jpg"></figure>'
        sheet = {"w": 600, "h": 800, "objs": [(3, 50, 300, 250, 400, 0)]}
        cells = [("Site", 50, 80, 75, 92), ("Weight", 150, 80, 190, 92), ("Delta", 50, 100, 80, 112), ("24.5", 150, 100, 175, 112)]
        with patch.object(evidence.regions, "scan", return_value=[sheet]), patch.object(evidence.regions, "lines", return_value=[cells]), \
             patch.object(core.printed, "read", return_value=core.printed.Print()):
            for fmt in ("xls", "xlsx", "ods"):
                out, = merge(fmt, [page], ["Site Delta Weight 24.5\n\n## Shipment 37"], pdf="x.pdf")
                self.assertEqual(out.count("Delta"), 1)
                self.assertIn(grid, out)
                self.assertIn("<picture_text>Shipment 37</picture_text>", out)

    def test_unrelated_prose_does_not_fill_ambiguous_slots(self):
        src = '<figure data-src="left.png"></figure>\n\n<figure data-src="right.png"></figure>'
        text, = merge("pdf", [src], ["Another paragraph"])
        self.assertNotIn("<picture_text>", text)
        self.assertEqual(text.count("Another paragraph"), 1)

    def test_logical_overflow_grouping(self):
        first, second = (Image.new("RGB", (50, 50)) for _ in range(2))
        first.info["native_page"] = second.info["native_page"] = 1
        with patch("atparser.mopd.render.pages", return_value=iter([first, second])), \
             patch("atparser.mopd.pipeline.merge", return_value=["content"]) as dispatch:
            from atparser.mopd.pipeline import _pages
            info = {"readings": [], "warnings": []}
            _pages(self.src, "html", ["text"], Resolver(self.src, "html"), Stub(), info)
            self.assertEqual(dispatch.call_args.args[2], ["Printed text\n\nPrinted text"])

    def test_unmatched_placeholders_remain_recoverable(self):
        from atparser.mopd.pipeline import _preserve_unmatched
        slot = '<figure data-kind="image" data-src="media/x.png"></figure>'
        info = {"warnings": []}
        result = _preserve_unmatched(["Before\n\n" + slot + "\n\nAfter"], info)
        self.assertIn("<!-- atparser figure p1f1 -->", result[0])
        self.assertEqual(info["unmatched_figures"]["p1f1"], slot)
        self.assertIn("After", result[0])
        self.assertNotIn("<picture_text>", result[0])

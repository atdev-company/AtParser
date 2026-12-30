"""Reflowable, mail and page reconstruction."""
import io
import unittest

from PIL import Image

from atparser.mopd.flow import merge
from atparser.mopd.flow_render import render


def figure(path):
    return f'<figure data-kind="image" data-src="{path}"></figure>'


def read_figure(text):
    return f'<figure data-type="chart"><picture_text>{text}</picture_text></figure>'


class ReflowMergeTests(unittest.TestCase):
    def test_html_link_and_inline_image(self):
        native = '[Example](https://example.test/doc) ' + figure("diagram.jpg")
        raw = "Example\n\n" + read_figure("Image detail")
        result, = merge("html", [native], [raw])
        self.assertIn("[Example](https://example.test/doc)", result)
        self.assertEqual(result.count("Example"), 1)
        self.assertEqual(result.count("Image detail"), 1)
        self.assertEqual(result.count("<figure"), 1)

    def test_prose_anchors_survive_link_normalization(self):
        native = "First paragraph.\n\n[Next](chapter.html)"
        raw = "First paragraph.\n\n$$x=12$$\n\nNext"
        for fmt in ("html", "md"):
            with self.subTest(fmt=fmt):
                result, = merge(fmt, [native], [raw])
                self.assertEqual(result, "First paragraph.\n\n$$x=12$$\n\n[Next](chapter.html)")

    def test_epub_chapter_alignment_and_running_head(self):
        a, b = "# Part A", "# Part B\n\n" + figure("cover.jpg")
        source = "<page_header>Book</page_header>\n\nPart B\n\n" + read_figure("Chapter label")
        first, second = merge("epub", [a, b], ["", source])
        self.assertEqual(first, a)
        self.assertEqual(second.count("Part B"), 1)
        self.assertNotIn("Book", second)
        self.assertIn("Chapter label", second)

    def test_eml_mime_headers_and_reply(self):
        mail = "# Greetings\n\n보낸 사람: test@example.test\n\n> Date quoted\n\n" + figure("cid:a")
        raw = "보낸 사람: error@example.test\n\n> Date quoted\n\n" + read_figure("Price 10")
        result, = merge("eml", [mail], [raw])
        self.assertIn("test@example.test", result)
        self.assertNotIn("error@example.test", result)
        self.assertEqual(result.count("Date quoted"), 1)
        self.assertEqual(result.count("Price 10"), 1)

    def test_msg_attachments_get_their_own_pictures(self):
        mail = "# Greetings\n\n## 첨부: A.png\n\n" + figure("att:A.png")
        mail += "\n\n## 첨부: B.png\n\n" + figure("att:B.png")
        raw = "Greetings\n\n첨부: A.png\n\n" + read_figure("Alpha")
        raw += "\n\n첨부: B.png\n\n" + read_figure("Bravo")
        result, = merge("msg", [mail], [raw])
        self.assertLess(result.index("Alpha"), result.index("## 첨부: B.png"))
        self.assertGreater(result.index("Bravo"), result.index("## 첨부: B.png"))

    def test_markdown_fence_and_visual(self):
        fence = "~~~html\n" + figure("example") + "\n~~~"
        native = fence + "\n\n[link](intro.html)\n\n" + figure("chart.png")
        result, = merge("md", [native], ["link\n\n" + read_figure("KPI")])
        self.assertIn(fence, result)
        self.assertIn("[link](intro.html)", result)
        self.assertEqual(result.count("KPI"), 1)

    def test_txt_does_not_retype_fixed_width_numbers(self):
        text = "00123   0099\n00001   0500"
        result, = merge("txt", [text], ["123 99\n1 500"])
        self.assertEqual(result, text)

    def test_preserve_when_failed_or_scan_only(self):
        for fmt in ("md", "txt", "epub", "html", "eml", "msg"):
            with self.subTest(fmt=fmt):
                self.assertEqual(merge(fmt, ["Body", ""], ["", "Only OCR"]), ["Body", "Only OCR"])
                self.assertEqual(merge(fmt, ["A", "B"], [""]), ["A", "B"])


class ReflowRenderTests(unittest.TestCase):
    def test_overflow_tags_chapter_and_keeps_picture(self):
        buf = io.BytesIO()
        with Image.new("RGB", (40, 50), "red") as source:
            source.save(buf, format="PNG")
        calls = []

        def resolve(tag, page):
            calls.append((tag, page))
            return buf.getvalue()

        native = ["# Chapter 1\n\n" + "가나다라마 " * 600, figure("chapter.png")]
        pages = list(render("book.epub", "epub", native, resolve))
        self.assertGreaterEqual(len(pages), 3)
        self.assertEqual([p.info["native_page"] for p in pages], [1] * (len(pages) - 1) + [2])
        self.assertEqual(calls, [(native[1], 2)])
        self.assertEqual(pages[-1].getpixel((pages[-1].width // 2, 75)), (255, 0, 0))
        self.assertTrue(all(p.mode == "RGB" for p in pages))

    def test_table_image_and_code(self):
        calls = []

        def resolve(tag, page):
            calls.append(page)
            return None

        body = "~~~html\n" + figure("example") + "\n~~~\n\n"
        body += "<table><tr><td>A</td><td>" + figure("chart") + "</td></tr></table>"
        rendered = list(render("article.md", "md", [body], resolve))
        self.assertEqual(calls, [1])
        self.assertEqual(len(rendered), 1)

    def test_native_fallback_for_other_formats(self):
        for fmt in ("hwp", "hwpx", "csv"):
            page, = render("unused", fmt, ["<table><tr><td>금액</td></tr></table>"],
                           lambda tag, n: None)
            self.assertEqual(page.info["native_page"], 1)
            self.assertLess(page.getextrema()[0][0], 255)


if __name__ == "__main__":
    unittest.main()

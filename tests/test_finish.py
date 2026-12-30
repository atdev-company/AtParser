"""Final page adjustments."""
import io
import unittest
from unittest import mock

from PIL import Image

from atparser.mopd import finish


def png(color, size=(48, 48)):
    out = io.BytesIO()
    Image.new("RGB", size, color).save(out, "PNG")
    return out.getvalue()


RED, BLUE, PHOTO = png("red"), png("blue"), png("green", (640, 420))
FILES = {"red.png": RED, "again.png": RED, "blue.png": BLUE, "photo.png": PHOTO}


def resolver(attrs, page):
    return next((raw for name, raw in FILES.items() if name in attrs), None)


def mark(name="red.png", inner="<picture_description>Red square</picture_description>"):
    return f'<figure data-kind="image" data-src="{name}" data-type="natural_image">\n{inner}\n</figure>'


class PictureBullets(unittest.TestCase):
    def run_on(self, page):
        return finish.picture_bullets([page], resolver)[0]

    def test_same_picture_in_front_of_every_paragraph_is_a_list(self):
        page = f"Before.\n\n{mark()}\n\nFirst item\n\n{mark('again.png')}\n\nSecond item\n\n{mark()}\n\nThird item\n\nAfter."
        self.assertEqual(self.run_on(page), "Before.\n\n- First item\n- Second item\n- Third item\n\nAfter.")

    def test_two_items_are_enough_and_two_lists_stay_apart(self):
        page = f"{mark()}\n\nA one\n\n{mark()}\n\nA two\n\nBetween.\n\n{mark('blue.png')}\n\nB one\n\n{mark('blue.png')}\n\nB two"
        self.assertEqual(self.run_on(page), "- A one\n- A two\n\nBetween.\n\n- B one\n- B two")

    def test_what_is_no_list_stays(self):
        for page in (f"{mark()}\n\nOnly one\n\nMore text.",
                     f"{mark()}\n\nOne\n\n{mark('blue.png')}\n\nTwo",
                     f"{mark('photo.png')}\n\nOne\n\n{mark('photo.png')}\n\nTwo",
                     f"{mark(inner='<picture_text>NEW</picture_text>')}\n\nOne\n\n{mark(inner='<picture_text>NEW</picture_text>')}\n\nTwo",
                     f"{mark()}\n\n# One\n\n{mark()}\n\n# Two",
                     f"{mark('gone.png')}\n\nOne\n\n{mark('gone.png')}\n\nTwo"):
            self.assertEqual(self.run_on(page), page)

    def test_a_resolver_that_fails_changes_nothing(self):
        page = f"{mark()}\n\nOne\n\n{mark()}\n\nTwo"
        self.assertEqual(finish.picture_bullets([page], mock.Mock(side_effect=OSError)), [page])

    def test_an_unusual_line_separator_changes_nothing(self):
        page = f"{mark()}\n\nOne\u2028more\n\n{mark()}\n\nTwo"
        self.assertEqual(self.run_on(page), page)


class TitleFirst(unittest.TestCase):
    HEAD = "<page_header>City Works · Bridge Repair</page_header>"

    def test_running_header_goes_below_the_title(self):
        self.assertEqual(finish.title_first([f"{self.HEAD}\n\n# Bridge Repair\n\nThe text.\n"]), [f"# Bridge Repair\n\n{self.HEAD}\n\nThe text.\n"])

    def test_several_running_lines_keep_their_order(self):
        page = f"{self.HEAD}\n<page_number>3</page_number>\n\n# Bridge Repair\n\nThe text."
        self.assertEqual(finish.title_first([page]), [f"# Bridge Repair\n\n{self.HEAD}\n<page_number>3</page_number>\n\nThe text."])

    def test_only_the_beginning_of_the_document(self):
        pages = ["# Bridge Repair\n\nThe text.", f"{self.HEAD}\n\n## Costs\n\nMore."]
        self.assertEqual(finish.title_first(pages), pages)
        self.assertEqual(finish.title_first(["", f"{self.HEAD}\n\n# Bridge Repair"])[1], f"# Bridge Repair\n\n{self.HEAD}")

    def test_never_past_anything_but_the_heading(self):
        for page in (f"{self.HEAD}\n\nA line of text\n\n# Later", f"{self.HEAD}\n\n{mark()}\n\n# Later", self.HEAD, "# Title\n\nText", ""):
            self.assertEqual(finish.title_first([page]), [page])

    def test_no_word_is_lost(self):
        page = f"{self.HEAD}\n\n# Bridge Repair\n\nThe text."
        self.assertEqual(sorted(finish.title_first([page])[0].split()), sorted(page.split()))


class WholePages(unittest.TestCase):
    FLOW = '<figure data-kind="image" data-bbox="0.100,0.300,0.600,0.700"></figure>'

    def sheet(self, letters, y, left=50, line=60):
        return {"w": 600, "h": 800, "objs": [[2, left + 8 * (i % line), y + 12 * (i // line), left + 6 + 8 * (i % line), y + 9 + 12 * (i // line), 0, 14] for i in range(letters)]}

    def run_on(self, native, *sheets):
        with mock.patch.object(finish.regions, "scan", return_value=list(sheets)) as scan:
            return finish.whole_pages("file.pdf", native), scan

    def test_outlined_text_beside_a_drawing(self):
        self.assertEqual(self.run_on([self.FLOW], self.sheet(200, 60))[0], [finish.PAGE])

    def test_a_page_with_nothing_but_outlined_text(self):
        self.assertEqual(self.run_on([""], self.sheet(200, 60))[0], [finish.PAGE])

    def test_the_letters_of_the_drawing_itself_do_not_count(self):
        self.assertEqual(self.run_on([self.FLOW], self.sheet(200, 300, left=70, line=30))[0], [self.FLOW])

    def test_a_few_marks_beside_a_picture_are_no_text(self):
        self.assertEqual(self.run_on([self.FLOW], self.sheet(20, 60))[0], [self.FLOW])

    def test_pages_with_text_are_not_even_looked_at(self):
        native = [f"Some text\n\n{self.FLOW}", finish.PAGE]
        result, scan = self.run_on(native)
        self.assertEqual(result, native)
        scan.assert_not_called()

    def test_an_unreadable_file_changes_nothing(self):
        self.assertEqual(self.run_on([self.FLOW])[0], [self.FLOW])


class Outlines(unittest.TestCase):
    def test_letters_drawn_as_outlines_in_the_form_of_a_scan(self):
        from atparser.mopd import finish
        sheet = {"w": 100, "h": 100, "objs": [[2, 10, 10, 18, 20, 20], [2, 50, 50, 58, 60, 20], [1, 0, 0, 5, 5, 0]]}
        self.assertEqual(finish._letters_beside(sheet, ""), 2)
        self.assertEqual(finish._letters_beside(sheet, '<figure data-bbox="0.4,0.4,0.7,0.7"></figure>'), 1)


if __name__ == "__main__":
    unittest.main()

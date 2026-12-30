"""Repeated pictures are read once."""
import unittest

from atparser.formats.legacy import _find_soffice
from test_second_look_flow import Views, answer, figure, png, run

TEXT = "# Report\n\n" + "\n\n".join(f"Part {n}.\n\n![s]({n % 2}.png)" for n in range(12)) + "\n"
SEEN = "# Report\n\n" + "\n\n".join(f"Part {n}." for n in range(12))


@unittest.skipUnless(_find_soffice(), "LibreOffice is not installed")
class Equal(unittest.TestCase):
    def test_one_reading_for_all_places(self):
        pictures = {"0.png": png((300, 200)), "1.png": png((310, 200), "red")}
        first = lambda im: figure("Main entrance" if im.width == 300 else "Side entrance")
        for mode in ("image", "page_hybrid"):
            model = Views(first, first, SEEN)
            out, record = run(TEXT, pictures, model, mode)
            self.assertEqual(model.seen.count("first"), 2)
            self.assertEqual((out.count("Main entrance"), out.count("Side entrance")), (6, 6))
            self.assertEqual(record["warnings"], [])

    def test_a_recovered_reading_serves_all_places(self):
        faulty = answer(figure("Main entrance", "Stairs")[:-len("</picture_text>\n</figure>")], "unclosed:<figure>")
        model = Views(faulty, figure("Main entrance", "Stairs", "Lift"), SEEN)
        out, _ = run(TEXT.replace("1.png", "0.png"), {"0.png": png()}, model)
        self.assertEqual((model.seen.count("first"), model.seen.count("second")), (1, 1))
        self.assertEqual(out.count("Stairs"), 12)

    def test_a_refused_reading_is_not_asked_for_again(self):
        model = Views(answer("", finish="length"), "", SEEN)
        out, _ = run(TEXT.replace("1.png", "0.png"), {"0.png": png()}, model, "image")
        self.assertEqual(model.seen, ["first"])
        self.assertEqual(out.count("<figure"), 12)


if __name__ == "__main__":
    unittest.main()

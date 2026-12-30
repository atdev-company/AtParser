"""Notation faults in readings."""
import unittest

from atparser.mopd import notation, pipeline


def res(raw, *faults, finish="stop"):
    return dict(raw=raw, finish=finish, ntok=9, violations=list(faults))


class Fake:
    batch_size = 4

    def __init__(self, *results):
        self.results, self.calls = list(results), 0

    def read(self, images):
        self.calls += len(images)
        return [self.results.pop(0) for _ in images]


class Notation(unittest.TestCase):
    def test_running_line_moves_to_the_footer(self):
        r = notation.repair(res("# A\n\nbody\n\n<page_number>XY-1 | page 2</page_number>", "page_number_not_numeric"))
        self.assertEqual(r["violations"], [])
        self.assertIn("<page_footer>XY-1 | page 2</page_footer>", r["raw"])
        self.assertIn("body", r["raw"])

    def test_plain_number_keeps_its_tag(self):
        raw = "a <page_number>- 3 -</page_number>"
        self.assertEqual(notation.repair(res(raw, "legacy_checkbox_glyph"))["raw"], raw)

    def test_structural_fault_is_still_rejected(self):
        r = res("<table><tr><td>1", "unclosed:<table>", "page_number_not_numeric")
        self.assertIs(notation.repair(r), r)
        self.assertFalse(pipeline._accepted(notation.repair(r)))

    def test_truncated_reading_is_still_rejected(self):
        self.assertFalse(pipeline._accepted(notation.repair(res("x", "legacy_checkbox_glyph", finish="length"))))

    def test_clean_result_is_untouched(self):
        r = res("x")
        self.assertIs(notation.repair(r), r)

    def test_pipeline_uses_the_page(self):
        fake, info = Fake(res("body <page_number>Page two</page_number>", "page_number_not_numeric")), dict(readings=[], warnings=[])
        out = list(pipeline._predict(fake, iter([({"page": 1}, object())]), info))
        self.assertIn("body", out[0][1])
        self.assertEqual((fake.calls, info["warnings"]), (1, []))


if __name__ == "__main__":
    unittest.main()

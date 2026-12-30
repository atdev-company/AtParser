"""Outline repair."""
import unittest

from atparser import outline


def heads(*items, body=()):
    out = [dict(t="p", role="heading", level=l, text=t, style={"size": s}) for l, t, s in items]
    for i in sorted(body, reverse=True):
        out.insert(i, dict(t="p", role="paragraph", text="Running text " * 12))
    return out


def run(ps, off=()):
    outline.repair(ps, {}, lambda k: k not in off)
    return [b["level"] for b in ps if b["role"] == "heading"]


class Title(unittest.TestCase):
    def test_title_goes_over_the_sections(self):
        ps = heads((4, "Lantern Voucher: the impact", 20), (1, "Introduction", 14), (3, "Health", 12), (1, "Conclusion", 14), body=(2,))
        self.assertEqual(run(ps), [1, 2, 4, 2])

    def test_largest_line_of_the_title_block(self):
        ps = heads((4, "Public consultation", 14), (4, "Lighthouse Stipend", 24), (1, "Contents", 14), (1, "Foreword", 14), (2, "Aims of it", 12))
        self.assertEqual(run(ps), [2, 1, 2, 2, 3])

    def test_not_a_title(self):
        self.assertEqual(run(heads((2, "Background", 14), (1, "Scope of work", 14), (1, "Results", 14))), [2, 1, 1])
        self.assertEqual(run(heads((2, "1. Aims", 14), (1, "Scope of work", 14), (1, "Results", 14))), [2, 1, 1])
        self.assertEqual(run(heads((3, "A small line", 9), (1, "Scope of work", 14), (1, "Results", 14))), [3, 1, 1])
        self.assertEqual(run(heads((3, "After some text", 14), (1, "Scope of work", 14), (1, "Results", 14), body=(0,))), [3, 1, 1])

    def test_switch(self):
        ps = heads((4, "Lantern Voucher: the impact", 20), (1, "Introduction", 14), (1, "Conclusion", 14))
        self.assertEqual(run(ps, off=("titledeep",)), [4, 1, 1])


class Series(unittest.TestCase):
    def test_one_series_one_level(self):
        ps = heads((1, "Handbook", 20), (2, "Part 1 - Aims", 14), (2, "Part 2 - Rules", 14), (3, "Part 3 - Fees", 14), (4, "Who pays", 12), (2, "Part 4 - Forms", 14))
        self.assertEqual(run(ps), [1, 2, 2, 2, 3, 2])

    def test_first_title_out_of_line(self):
        ps = heads((1, "Handbook", 20), (4, "Step 1 Apply", 14), (2, "Step 2 Wait", 14), (2, "Step 3 Pay", 14))
        self.assertEqual(run(ps), [1, 2, 2, 2])

    def test_series_that_starts_again_stays(self):
        ps = heads((1, "Handbook", 20), (2, "1. Aims", 14), (2, "2. Rules", 14), (2, "Annex", 14), (3, "1. Form", 12), (3, "2. Fees", 12))
        self.assertEqual(run(ps), [1, 2, 2, 2, 3, 3])

    def test_switch(self):
        ps = heads((1, "Handbook", 20), (2, "Part 1 - Aims", 14), (2, "Part 2 - Rules", 14), (3, "Part 3 - Fees", 14))
        self.assertEqual(run(ps, off=("numpeers",)), [1, 2, 2, 3])


if __name__ == "__main__":
    unittest.main()

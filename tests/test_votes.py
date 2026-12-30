"""Heading votes."""
import unittest
from unittest import mock

from atparser.mopd import votes
from atparser.mopd.core import norm


def doc(*items):
    return {"kids": [{"type": "paragraph", "content": text, "font": "F", "font size": size, "bold": bold, "text color": "#000"}
                     for text, size, bold in items]}


BODY = ("body text of the document that is longer than every heading in it, so that its size is the usual one", 10.0, False)


def run(native, ocr, tree, on="alike,top"):
    with mock.patch.object(votes, "ON", frozenset(on.split(","))):
        return votes.apply(list(native), native, ocr, tree)


class TestAlike(unittest.TestCase):
    tree = doc(("One", 12.0, True), ("Two", 12.0, True), ("Three", 12.0, True), ("Plain", 10.0, False), BODY)

    def test_a_line_that_looks_like_the_headings(self):
        native = ["## One\n\nThree\n\n## Two\n\nPlain\n\n" + BODY[0]]
        ocr = ["## One\n\n## Three\n\n## Two\n\n## Plain\n\n" + BODY[0]]
        self.assertEqual(run(native, ocr, self.tree, "alike"), ["## One\n\n## Three\n\n## Two\n\nPlain\n\n" + BODY[0]])

    def test_one_heading_is_no_habit(self):
        native = ["## One\n\nThree\n\n" + BODY[0]]
        self.assertEqual(run(native, ["## One\n\n## Three\n\n" + BODY[0]], self.tree, "alike"), native)

    def test_the_look_of_the_running_text_marks_no_heading(self):
        tree = doc(("One", 10.0, False), ("Two", 10.0, False), ("Three", 10.0, False), BODY)
        native = ["## One\n\nThree\n\n## Two\n\n" + BODY[0]]
        self.assertEqual(run(native, ["## One\n\n## Three\n\n## Two\n\n" + BODY[0]], tree, "alike"), native)

    def test_the_same_words_again_have_no_mark(self):
        tree = doc(("One", 12.0, True), ("Two", 12.0, True), ("One", 12.0, True), BODY)
        native = ["## One\n\n## Two\n\nOne\n\n" + BODY[0]]
        self.assertEqual(run(native, ["## One\n\n## Two\n\n" + BODY[0]], tree, "alike"), native)
        self.assertEqual(run(native, ["## One\n\n## Two\n\n## One"], tree, "alike"), ["## One\n\n## Two\n\n## One\n\n" + BODY[0]])
        tree["kids"][2]["bold"] = False
        self.assertEqual(run(native, ["## One\n\n## Two\n\n## One"], tree, "alike"), native)

    def test_a_table_cell_does_not_lend_its_look(self):
        tree = doc(("One", 12.0, True), ("Two", 12.0, True), ("Three", 10.0, False), BODY)
        tree["kids"].insert(0, {"type": "table", "rows": [{"cells": [{"kids": doc(("Three", 12.0, True))["kids"]}]}]})
        native = ["## One\n\nThree\n\n## Two\n\n" + BODY[0]]
        self.assertEqual(run(native, ["## One\n\n## Three\n\n## Two\n\n" + BODY[0]], tree, "alike"), native)

    def test_a_letterhead_above_the_title_is_no_heading(self):
        tree = doc(("Harbour Office", 12.0, True), ("Notice on parking", 16.0, True), ("One", 12.0, True), ("Two", 12.0, True), ("Three", 12.0, True), BODY)
        native = ["Harbour Office\n\n# Notice on parking\n\n## One\n\n## Two\n\nThree\n\n" + BODY[0]]
        ocr = ["## Harbour Office\n\n# Notice on parking\n\n## One\n\n## Two\n\n## Three\n\n" + BODY[0]]
        self.assertEqual(run(native, ocr, tree, "alike"), ["Harbour Office\n\n# Notice on parking\n\n## One\n\n## Two\n\n## Three\n\n" + BODY[0]])


class TestTop(unittest.TestCase):
    tree = doc(("First", 18.0, True), ("Second", 18.0, True), ("Third", 18.0, True), ("Small", 12.0, True), BODY)

    def test_equal_to_the_title_side_by_side(self):
        native = ["# First\n\n## Second\n\n### Small"]
        self.assertEqual(run(native, ["# First\n\n# Second\n\n## Small"], self.tree, "top"), ["# First\n\n# Second\n\n## Small"])

    def test_one_title_over_everything(self):
        native = ["# First\n\n## Second\n\n## Third"]
        self.assertEqual(run(native, ["# First\n\n## Second\n\n## Third"], self.tree, "top"), native)

    def test_both_are_on(self):
        self.assertEqual(votes.ON, {"alike", "top"})

    def test_other_pages_give_way_to_the_page_of_the_title(self):
        native = ["# First\n\n## Second\n\n## Third"]
        self.assertEqual(run(native, ["# First", "# Second", "# Third"], self.tree, "top"), ["# First\n\n# Second\n\n# Third"])
        self.assertEqual(run(native, ["# First\n\n## Second", "# Third"], self.tree, "top"), native)

    def test_smaller_letters(self):
        native = ["# First\n\n## Small"]
        self.assertEqual(run(native, ["# First\n\n# Small"], self.tree, "top"), native)

    def test_without_a_look_the_mark_is_not_enough(self):
        native = ["# First\n\n## Second"]
        self.assertEqual(run(native, ["# First\n\n# Second"], {"kids": [{"content": "First"}, {"content": "Second"}]}), native)

    def test_a_heading_keeps_its_distance_to_its_parent(self):
        native = ["# First\n\n## Second\n\n## Third\n\n### Small"]
        self.assertEqual(run(native, ["# First\n\n# Second", "## Third\n\n## Small"], self.tree, "top"),
                         ["# First\n\n# Second\n\n## Third\n\n### Small"])
        self.assertEqual(run(native, ["# First\n\n# Second\n\n## Third\n\n## Small"], self.tree, "top"), native)

    def test_the_same_level_below_one(self):
        native = ["# First\n\n## Second\n\n## Third"]
        self.assertEqual(run(native, ["## First\n\n## Second\n\n## Third"], self.tree, "top"), ["# First\n\n# Second\n\n# Third"])

    def test_letters_of_the_body_size_are_no_title_look(self):
        tree = doc(("First", 10.0, True), ("Second", 10.0, True), ("Third", 10.0, True), BODY)
        native = ["# First\n\n## Second\n\n## Third"]
        self.assertEqual(run(native, ["## First\n\n## Second\n\n## Third"], tree, "top"), native)


class TestApply(unittest.TestCase):
    native = ["# First\n\n\n## Second  \n\n\n- item\n\n<table><tr><td>Second</td></tr></table>\n", "```\n## Second\n```\n"]
    ocr = ["# First\n\n# Second\n\n- item", "text"]
    tree = doc(("First", 18.0, True), ("Second", 18.0, True), BODY)

    def test_only_the_marks_change(self):
        out = run(self.native, self.ocr, self.tree)
        self.assertEqual(out, [self.native[0].replace("## Second", "# Second"), self.native[1]])

    def test_added_lines_are_not_touched(self):
        pages = ["# First\n\n## Read"]
        with mock.patch.object(votes, "ON", frozenset(["top"])):
            self.assertEqual(votes.apply(pages, ["# First"], ["# First\n\n# Read"], self.tree), pages)

    def test_switch_and_empty_reading(self):
        self.assertEqual(run(self.native, self.ocr, self.tree, ""), self.native)
        self.assertEqual(run(self.native, ["", ""], self.tree), self.native)
        self.assertEqual(run(self.native, self.ocr, None), run(self.native, self.ocr, {}))

    def test_text_is_the_same(self):
        out = run(self.native, self.ocr, self.tree)
        self.assertEqual([norm(p) for p in out], [norm(p) for p in self.native])


if __name__ == "__main__":
    unittest.main()

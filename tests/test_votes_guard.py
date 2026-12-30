"""Guards of heading votes."""
import unittest

from atparser.mopd import votes


class Guard(unittest.TestCase):
    heads = ["Scope", "Terms of use", "Who can apply"]

    def test_a_short_line_may_become_a_heading(self):
        self.assertFalse(votes._no_title("What you need", 2, self.heads))
        self.assertFalse(votes._no_title("Can I apply twice?", 3, self.heads))

    def test_no_second_document_title(self):
        self.assertTrue(votes._no_title("What you need", 1, self.heads))

    def test_no_sentence(self):
        self.assertTrue(votes._no_title("Send the form to the office.", 2, self.heads))
        self.assertTrue(votes._no_title("**Send the form to the office.**", 2, self.heads))
        self.assertFalse(votes._no_title("Send it.", 2, ["Read it.", "Sign it."]))

    def test_no_line_much_longer_than_the_headings(self):
        self.assertTrue(votes._no_title("a" * 80, 2, self.heads))
        self.assertFalse(votes._no_title("a" * 80, 2, ["b" * 70, "c" * 20]))


class WhereVotesCount(unittest.TestCase):
    def test_only_word_processor_documents(self):
        for f in ("docx", "doc", "odt", "rtf"):
            self.assertTrue(votes.checked(f, f), f)
        for f in ("pptx", "ppt", "odp", "pdf", "html", "md", "xlsx", "hwp", "hwpx"):
            self.assertFalse(votes.checked(f, f), f)

    def test_not_for_documents_written_by_hangul(self):
        self.assertFalse(votes.checked("odt", "hwpx"))
        self.assertFalse(votes.checked("docx", "hwp"))


if __name__ == "__main__":
    unittest.main()

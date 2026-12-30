"""List levels of picture pages."""
import unittest
from atparser.mopd.listlevels import page


class Levels(unittest.TestCase):
    def test_bullets_of_two_kinds(self):
        self.assertEqual(page("## Dates\n\n• Lift\n- Monday\n- Friday\n• Pool\n- Sunday\n\nEnd."), "## Dates\n\n- Lift\n  - Monday\n  - Friday\n- Pool\n  - Sunday\n\nEnd.")

    def test_numbers_and_empty_lines_between_the_outer_items(self):
        self.assertEqual(page("1. Apply\n(1) Form\n(2) Fee\n\n2. Visit\n(1) Desk"), "1. Apply\n  (1) Form\n  (2) Fee\n\n2. Visit\n  (1) Desk")

    def test_syllables_and_three_levels(self):
        self.assertEqual(page("1. 접수\n가. 서류\n- 사본\n나. 요금\n2. 심사"), "1. 접수\n  가. 서류\n    - 사본\n  나. 요금\n2. 심사")

    def test_letters_up_to_i(self):
        text = "1. One\n" + "\n".join(f"{c}) x" for c in "abcdefghij")
        self.assertEqual(page(text), "1. One\n" + "\n".join(f"  {c}) x" for c in "abcdefghij"))

    def test_marks_that_look_alike_are_one_level(self):
        self.assertEqual(page("• a\n· b\n• c\n– d\n- e"), "- a\n- b\n- c\n  - d\n  - e")

    def test_two_lists_stay_two(self):
        self.assertEqual(page("- a\n- b\n\n1. c\n2. d"), "- a\n- b\n\n1. c\n2. d")

    def test_an_inner_list_begins_at_its_beginning(self):
        self.assertEqual(page("1. a\n(4) b"), "1. a\n(4) b")

    def test_a_list_with_indents_is_left_alone(self):
        text = "- a\n  1. b\n  2. c\n- d"
        self.assertEqual(page(text), text)

    def test_an_item_in_two_lines(self):
        self.assertEqual(page("1. a\n(1) long\nend\n(2) b"), "1. a\n  (1) long\n  end\n  (2) b")

    def test_code_tables_and_figures(self):
        for text in ("```\n* a\n- b\n```", "<figure>\n<picture_text>1. a\n- b</picture_text>\n</figure>", "Text - more\n\n고. 말", "<table>\n<tr><td>\n• a\n- b\n</td></tr>\n</table>"):
            self.assertEqual(page(text), text)


if __name__ == "__main__":
    unittest.main()

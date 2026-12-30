"""Spelling correction from file text."""
import unittest
from atparser.mopd import respell

BODY = "# 가온솜 문화센터 안내\n\n가온솜 문화센터는 쉽니다.\n\n가온솜 문화센터 이용 시간\n\nHarbour Library opens at 9.\n\nThe Harbour Library is closed on Monday."
P = lambda *lines: '<figure data-type="other">\n<picture_text>' + "\n".join(lines) + "</picture_text>\n</figure>"  # noqa: E731


class Respell(unittest.TestCase):
    def one(self, *lines, body=BODY):
        page = body + "\n\n" + P(*lines)
        return respell.pages([page], [body])[0][len(body) + 2:]

    def test_one_part_of_a_syllable(self):
        self.assertEqual(self.one("가온송 문화센터 배치도"), P("가온솜 문화센터 배치도"))

    def test_a_letter_of_a_latin_word(self):
        self.assertEqual(self.one("Herbour Library"), P("Harbour Library"))

    def test_another_syllable_or_company_stays(self):
        for line in ("가온별 문화센터", "가온송 도서관", "가온송", "Harbour Librarian", "가온송문화센터", "HArbour Library"):
            self.assertEqual(self.one(line), P(line))

    def test_numbers_and_known_words_stay(self):
        body = "모델 K210 안내\n\n모델 K210 부품\n\n북쪽 창고\n\n북촌 창고 북촌 창고\n\n북쪽 문"
        self.assertEqual(self.one("모델 K310", "북쪽 창고", body=body), P("모델 K310", "북쪽 창고"))

    def test_once_is_no_proof(self):
        self.assertEqual(self.one("가온송 문화센터", body="가온솜 문화센터"), P("가온송 문화센터"))

    def test_the_text_of_the_file_is_never_touched(self):
        page = "가온송 문화센터\n\n" + P("지도")
        self.assertEqual(respell.pages([page], [BODY]), [page])


if __name__ == "__main__":
    unittest.main()

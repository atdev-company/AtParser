"""Forms made of small tables in HWP files."""
import os
import unittest

from test_hwp_looks import BODY, cell, heads, hwpx, line, run, table


def row(*pairs):
    n = 2 * len(pairs)
    cells = [c for i, (a, b) in enumerate(pairs) for c in (cell(0, 2 * i, 48000 // n, line(a, "bold")), cell(0, 2 * i + 1, 48000 // n, *[line(x) for x in b.split("|")]))]
    return table(1, n, cells)


def doc(*parts):
    return run(hwpx(line("시설 점검표", "big", "CENTER"), line(BODY), *parts, line(BODY)))


class FieldRows(unittest.TestCase):
    def test_rows_of_a_form_stay_rows(self):
        md = doc(row(("인명 피해", "부상 7명"), ("재산 피해", "약 89만 원")), line(BODY), row(("발생 경위", "전기 배선에서 불이 났다")))
        self.assertIn("| 인명 피해 | 부상 7명 | 재산 피해 | 약 89만 원 |", md)
        self.assertIn("| 발생 경위 | 전기 배선에서 불이 났다 |", md)
        self.assertEqual(len(heads(md)), 1)

    def test_box_of_several_paragraphs_stays_a_row(self):
        md = doc(row(("종합 의견", "배수로 청소를 먼저 할 것을 권한다|전체 항목을 다음 달까지 고칠 것")))
        self.assertIn("| 종합 의견 |", md)
        self.assertEqual(len(heads(md)), 1)

    def test_one_masthead_row_stays_a_line(self):
        md = run(hwpx(row(("보도시점", "내일 조간"), ("배포일시", "오늘 오후")), line("새 제도를 시작한다", "big", "CENTER"), line(BODY), line(BODY)))
        self.assertNotIn("|", md)
        self.assertIn("보도시점 내일 조간 배포일시 오늘 오후", md)

    def test_numbered_banners_are_no_fields(self):
        md = doc(row(("1", "추진 배경")), line(BODY), row(("2", "추진 계획")), line(BODY))
        self.assertNotIn("|", md)

    def test_switch(self):
        os.environ["ATPARSER_HCONV"] = "-fieldrow"
        try:
            md = doc(row(("발생 장소", "본관 지하 전기실")), line(BODY), row(("발생 경위", "전기 배선에서 불이 났다")))
        finally:
            del os.environ["ATPARSER_HCONV"]
        self.assertNotIn("| 발생 경위 |", md)


if __name__ == "__main__":
    unittest.main()

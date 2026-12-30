"""Workbook owner and context marks."""
import os
import sys
import tempfile
import unittest
from pathlib import Path

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser.convert import convert  # noqa: E402
from atparser.formats import sheetmark as M, sheetwho as W  # noqa: E402
from atparser.mdapi import to_markdown  # noqa: E402

try:
    import openpyxl
except ImportError:
    openpyxl = None

KO = [["번호", "품목", "수량"], ["1", "의자", "4"], ["2", "책상", "7"], ["3", "선반", "2"]]
EN = [["Item", "Qty", "Cost"], ["Chair", "4", "120"], ["Desk", "7", "900"], ["Lamp", "2", "40"]]
LONG = [["No", "Item", "Place", "Price"]] + [[str(i), "Lamp number %d" % i, "Hall %d" % (i % 3), "%d,500" % i] for i in range(1, 80)]


def table(rows):
    return {"t": "table", "rows": [[{"r": r, "c": c, "rs": 1, "cs": 1, "header": r == 0 and len(rows) > 2 and len(rows[0]) > 2, "kids": [{"t": "p", "text": x}] if x else []} for c, x in enumerate(row)] for r, row in enumerate(rows)]}


def who(*sheets):
    parts = [[{"t": "p", "text": "Sheet%d" % i, "sheet_name": True}] + [{"t": "p", "text": x} if isinstance(x, str) else table(x) for x in s] for i, s in enumerate(sheets, 1)]
    return W.who(parts, [M.first_text(p[1:]) for p in parts])


class Names(unittest.TestCase):
    def test_what_is_an_organisation(self):
        for t, n in (("Ashwick Housing Trust", "Ashwick Housing Trust"), ("Department for Lighthouses, Tide and Coast Affairs", "Department for Lighthouses, Tide and Coast Affairs"),
                     ("Bank of Eldmoor", "Bank of Eldmoor"), ("Department of Lamps and Harbour Works (DLHW)", "Department of Lamps and Harbour Works"), ("St. Wren's Hospital", "St. Wren's Hospital"),
                     ("National Tides Office", "National Tides Office"), ("가람도로공사 시설처", "가람도로공사"), ("가온특별시 나래구청 총무과", "가온특별시 나래구청"), ("㈜한빛소프트", "㈜한빛소프트"), ("통계청", "통계청"),
                     ("株式会社青空商事", "株式会社青空商事"), ("云川市统计局", "云川市统计局"), ("Universität Veldau", "Universität Veldau")):
            self.assertEqual((W.org_at(t) or [None])[0], n, t)

    def test_what_is_none(self):
        for t in ("Finance Department", "Head Office", "Local Authority", "Human Resources Department", "Sales Office", "Lantern Keeping Act 2018", "Department for Paper Kites Chart of Accounts", "To/From Airport",
                  "운영위원회", "옥상방수공사", "도로공사", "동영상시청", "재활용신청", "세부"):
            self.assertIsNone(W.org_at(t), t)


class Who(unittest.TestCase):
    def test_labels(self):
        self.assertEqual(who(["연구비 집행 내역", [["과제명", "해조류 양식 기술 개발"], ["주관기관", "동해해양연구소"], ["연구책임자", "박지훈"]], KO]), ("동해해양연구소", "해조류 양식 기술 개발"))
        self.assertEqual(who(["Budget", EN], ["About", [["Project title", "Coral Nursery Pilot"], ["Lead organisation", "Bluewater Marine Institute"], ["Start date", "2025-03-01"]]]), ("Bluewater Marine Institute", "Coral Nursery Pilot"))
        self.assertEqual(who(["일정표", "프로젝트명: 차세대 ERP 전환 | PM: 정하늘 | 수행사: 가람소프트", KO]), ("가람소프트", "차세대 ERP 전환"))
        self.assertEqual(who(["급식 식단표", KO, "문의: 해맑은어린이집 (031-000-0008)"])[0], "해맑은어린이집")
        self.assertEqual(who(["Zählerstände 2025", EN, "Erstellt von: Stadtwerke Veldau GmbH"])[0], "Stadtwerke Veldau GmbH")
        self.assertEqual(who(["体育館利用", "会社名：株式会社みなと商事", KO])[0], "株式会社みなと商事")
        self.assertEqual(who(["Staff list", "Organisation", "Calder & Webb Ltd", "Project", "Night Bus Trial", EN]), ("Calder & Webb Ltd", "Night Bus Trial"))

    def test_a_label_over_its_value(self):
        self.assertEqual(who(["Coverage", "Author", "Vaccine team, Norwell Institute (NI)", EN])[0], "Norwell Institute")
        self.assertEqual(who(["Coverage", "Published by:", "Norwell Institute", EN])[0], "Norwell Institute")
        self.assertEqual(who(["Coverage", "Contact", "Dana Pruitt, Finance", EN]), (None, None))

    def test_persons_and_departments_are_no_organisation(self):
        for t in ("Prepared by: Finance Department", "Author: Dana Pruitt", "작성자: 김민수", "담당부서: 경영지원팀", "Contact: Paula Dietz, ext. 4711"):
            self.assertEqual(who(["Training records", EN, t]), (None, None), t)

    def test_a_column_with_one_name(self):
        self.assertEqual(who(["체험학습 명단", [["학교명", "학년", "이름"], ["새빛초등학교", "3", "김가온"], ["새빛초등학교", "4", "이나래"], ["새빛초등학교", "4", "박도윤"]]])[0], "새빛초등학교")
        self.assertEqual(who(["List", [["Company", "City"], ["Vantor Robotics", "Oslo"], ["Pine Ltd", "Bern"], ["Yolo Inc", "Rome"]]]), (None, None))

    def test_sources_suppliers_customers(self):
        for s in (["Prices", EN, "Source: Tidal Bank, Blue Sheet"], ["물가 동향", KO, "출처: 가람은행"], ["납품 내역", KO, "납품: 대륙상사"], ["Log", EN, "Delivered by Barlow Supplies Ltd"], ["Order", [["Supplier", "Brightway Tools Ltd"], ["Order no.", "PO-118"]], EN],
                  ["납품 내역서", [["공급자", "상호", "대성상사"], ["", "대표자", "이철수"]], KO], ["후원금", KO, "한마음복지센터장 귀하"], ["Notes", EN, "The factors are taken from the tool produced by the Hotel Partnership Ltd."]):
            self.assertEqual(who(s), (None, None), s)
        self.assertEqual(who(["Prices", EN, "Source: Norwell Institute internal records"])[0], "Norwell Institute")
        self.assertEqual(who(["문서", [["기관명", "가람물산"], ["기준일", "2024-06-15"], ["공급업체", "신우산업"]], KO])[0], "가람물산")

    def test_sentences(self):
        for t, n in (("This workbook was compiled by Vireo Analytics and is updated every month.", "Vireo Analytics"), ("이 자료는 해솔관광공사에서 작성한 것으로 매달 수정합니다.", "해솔관광공사"), ("산들시청이(가) 분기마다 발행하는 자료입니다.", "산들시청"),
                     ("※ 본 문서는 한결의료재단의 내부 자료로 외부 유출을 금합니다.", "한결의료재단"), ("\u00a9 Aldermoor Town Council 2025. All rights reserved.", "Aldermoor Town Council"),
                     ("For questions about this file please contact Nethergale Housing Association on 020 0000 0002.", "Nethergale Housing Association"), ("Produced by a consultant for the Department of Lamps and Harbour Works (DLHW)", "Department of Lamps and Harbour Works")):
            self.assertEqual(who(["Log 2025", EN, t])[0], n, t)

    def test_lines_and_titles(self):
        self.assertEqual(who(["운영 실적", "가람시설관리공단 교통사업처", KO])[0], "가람시설관리공단")
        self.assertEqual(who(["출자금 현황", KO], ["이력", KO, "푸른들협동조합 총무과"])[0], "푸른들협동조합")
        self.assertEqual(who(["Half-year results", EN], ["Vireo Analytics monthly visitors", EN], ["Vireo Analytics sign-in sheet", EN])[0], "Vireo Analytics")
        self.assertEqual(who(["Half-year results", EN], ["Pinehurst County Council fee schedule", EN])[0], "Pinehurst County Council")
        self.assertEqual(who(["민원 처리 현황 (가람구청)", KO], ["세부", KO])[0], "가람구청")

    def test_a_project_or_a_department_behind_the_name(self):
        for t, o, p in (("Ashwick Housing Trust Library Roof Repair project", "Ashwick Housing Trust", "Library Roof Repair"), ("Vireo Analytics Night Bus Trial project", "Vireo Analytics", "Night Bus Trial"),
                        ("Calder & Webb Ltd Facilities", "Calder & Webb Ltd", None), ("해솔관광공사 옥상 태양광 설치 사업", "해솔관광공사", "옥상 태양광 설치"), ("해솔관광공사 | 기획팀 | 2025-03-01", "해솔관광공사", None)):
            self.assertEqual(who(["Survey of users 2025", t, EN]), (o, p), t)

    def test_a_sheet_in_the_middle_of_a_large_workbook_speaks_for_itself(self):
        s = [["Title page", EN]] + [["Part %d of the handbook" % i, EN] for i in range(9)]
        s[5] = ["Annex rules", EN, "Published by: Norwell Institute"]
        self.assertEqual(who(*s), (None, None))
        s[1] = ["Contents of the handbook", EN, "Published by: Norwell Institute"]
        self.assertEqual(who(*s)[0], "Norwell Institute")

    def test_two_names_or_a_list_give_none(self):
        self.assertIsNone(who(["Report", EN, "Published by: Norwell Institute", "Published by: Ashwick Housing Trust"])[0])
        self.assertIsNone(who(["Bodies", "QVRA Education Ltd", "OVNE Limited", "Royal Kestrel Society", "Open Harbour College"])[0])
        self.assertIsNone(who(["Plans", EN, "Project: Night Bus Trial"], ["More", EN, "Project: Roof Garden Extension"])[1])
        self.assertIsNone(who(["예산", [["사업명", "예산액", "집행액"], ["서고 이전", "100", "50"], ["배관 교체", "200", "70"]]])[1])
        self.assertEqual(who(["Costs", "HM Ferry & Lighthouse Service", "Ministry of Harbour", EN])[0], "HM Ferry & Lighthouse Service")

    def test_empty_fields(self):
        self.assertEqual(who(["Form", [["Organisation Name:", ""], ["Project Name:", ""]], EN]), (None, None))
        self.assertEqual(who(["Form", [["Organisation", "[Name of organisation]"], ["Project name", "[Name of school/college]"]], EN]), (None, None))
        self.assertEqual(who(["Form", "Project Name: Map Reference:", EN]), (None, None))


@unittest.skipIf(openpyxl is None, "openpyxl")
class Marks(unittest.TestCase):
    def book(self, sheets, d):
        wb = openpyxl.Workbook()
        wb.remove(wb.active)
        for n, rows in sheets:
            ws = wb.create_sheet(n)
            for r in rows:
                ws.append(r)
        p = os.path.join(d, "w.xlsx")
        wb.save(p)
        return p

    def test_a_note_names_the_organisation_everywhere(self):
        with tempfile.TemporaryDirectory() as d:
            p = self.book([("Main", [["Half-year results 2025"], [], *EN]), ("Detail", [*LONG, [], ["Ask Ben Lowe."], ["Prepared by Ashwick Housing Trust, Finance"], ["Project: Night Bus Trial"]])], d)
            on, off = to_markdown(p), to_markdown(p, cfg={"hc_sheetissuer": False, "hc_sheetsingle": False, "hc_sheetorgline": False})
            self.assertIn("# Main\n\n<!-- document: Ashwick Housing Trust \u00b7 Night Bus Trial -->\n\nHalf-year results 2025", on)
            t = "<!-- document: Half-year results 2025 \u00b7 Ashwick Housing Trust \u00b7 Night Bus Trial -->"
            self.assertIn("# Detail\n\n<table><caption>%s</caption>" % t, on)
            self.assertIn("</table>\n\n%s\nAsk Ben Lowe." % t, on)
            self.assertNotIn("Trust \u00b7", off)
            a = [m for _, m in convert(p, d, mode="parser", log=None, cfg={"table_format": "html"})[1]]
            _, b, s = convert(p, d, mode="parser", log=None, cfg={"table_format": "html", "_context_later": True})
            self.assertNotIn("document:", "".join(m for _, m in b))
            self.assertEqual([x.strip("\n") for x in M.put([m for _, m in b], s["context_mark_sheets"])], [x.strip("\n") for x in a])

    def test_one_sheet(self):
        with tempfile.TemporaryDirectory() as d:
            long = to_markdown(self.book([("Main", [["Repairs log 2025"], [], *LONG, [], ["Prepared by Ashwick Housing Trust"]])], d))
            self.assertIn("<caption><!-- document: Ashwick Housing Trust -->Repairs log 2025</caption>", long)
            self.assertNotIn("document:", to_markdown(self.book([("Main", [["Repairs log 2025"], [], *EN, [], ["Prepared by Ashwick Housing Trust"]])], d)))

    def test_a_cut_title_keeps_its_organisation(self):
        with tempfile.TemporaryDirectory() as d:
            got = to_markdown(self.book([("견적서", [["다온식품 견적서"], [], *KO]), ("거래조건", [["거래조건"], [], *KO])], d))
            self.assertIn("# 거래조건\n\n<!-- document: 다온식품 견적서 -->", got)


if __name__ == "__main__":
    unittest.main()

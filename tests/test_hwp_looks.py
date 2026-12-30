"""Visual cues of HWP documents."""
import contextlib
import io
import os
import re
import struct
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
os.environ.setdefault("ATPARSER_HEADING_MODEL_KO", "off")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from atparser import cellgap, hwpband, hwpclass, hwpfront, hwplevel, hwplist, hwplook, structure  # noqa: E402
from atparser.convert import convert  # noqa: E402
from atparser.formats import hwp5  # noqa: E402

BODY = "이 문장은 표나 제목이 아닌 보통 본문이며 두 줄에 걸쳐 이어지고 마침표로 끝난다."


NS = ('xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" '
      'xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" xmlns:opf="http://www.idpf.org/2007/opf/"')
CHAR = {"body": (1500, 0, "#000000"), "bold": (1500, 1, "#000000"), "big": (2600, 1, "#000000"), "band": (1700, 1, "#000000"), "note": (1100, 0, "#000000"), "white": (1700, 1, "#FFFFFF")}
ALIGN = ("LEFT", "CENTER", "RIGHT", "JUSTIFY")
EDGE = {"none": "", "all": "lrtb", "top": "t", "bottom": "b"}


def hwpx(*parts):
    chars = "".join('<hh:charPr id="%d" height="%d" textColor="%s">%s</hh:charPr>' % (i, h, col, "<hh:bold/>" if b else "") for i, (h, b, col) in enumerate(CHAR.values()))
    paras = "".join('<hh:paraPr id="%d"><hh:align horizontal="%s"/></hh:paraPr>' % (i, a) for i, a in enumerate(ALIGN))
    side = lambda on, name: '<hh:%sBorder type="%s" width="0.12 mm" color="#000000"/>' % (name, "SOLID" if on else "NONE")  # noqa: E731
    fill = lambda i, e, brush="": '<hh:borderFill id="%d">%s%s</hh:borderFill>' % (i, "".join(side(k in e, n) for k, n in zip("lrtb", ("left", "right", "top", "bottom"))), brush)  # noqa: E731
    fills = "".join(fill(i + 1, e) for i, e in enumerate(EDGE.values())) + fill(9, "lrtb", '<hc:fillBrush><hc:winBrush faceColor="#00468C" hatchColor="#000000" alpha="0"/></hc:fillBrush>')
    head = ('<?xml version="1.0" encoding="UTF-8"?><hh:head %s><hh:refList><hh:borderFills>%s</hh:borderFills><hh:charProperties>%s</hh:charProperties><hh:paraProperties>%s</hh:paraProperties>'
            '<hh:styles><hh:style id="0" type="PARA" name="바탕글" engName="Normal" paraPrIDRef="0" charPrIDRef="0"/></hh:styles></hh:refList></hh:head>' % (NS, fills, chars, paras))
    sec = '<?xml version="1.0" encoding="UTF-8"?><hs:sec %s>%s</hs:sec>' % (NS, "".join(parts))
    hpf = ('<?xml version="1.0" encoding="UTF-8"?><opf:package %s><opf:manifest><opf:item id="header" href="Contents/header.xml" media-type="application/xml"/><opf:item id="section0" '
           'href="Contents/section0.xml" media-type="application/xml"/></opf:manifest><opf:spine><opf:itemref idref="header"/><opf:itemref idref="section0"/></opf:spine></opf:package>' % NS)
    b = io.BytesIO()
    with zipfile.ZipFile(b, "w") as z:
        for name, data in (("mimetype", "application/hwp+zip"), ("Contents/content.hpf", hpf), ("Contents/header.xml", head), ("Contents/section0.xml", sec)):
            z.writestr(name, data)
    return b.getvalue()


def line(text, char="body", align="JUSTIFY", brk=0):
    return ('<hp:p id="1" paraPrIDRef="%d" styleIDRef="0" pageBreak="%d"><hp:run charPrIDRef="%d"><hp:t>%s</hp:t></hp:run></hp:p>'
            % (ALIGN.index(align), brk, list(CHAR).index(char), text.replace("&", "&amp;").replace("<", "&lt;")))


def cell(r, c, width, *lines, edge="all", cs=1, rs=1):
    fill = 9 if edge == "dark" else list(EDGE).index(edge) + 1
    return ('<hp:tc borderFillIDRef="%d"><hp:subList>%s</hp:subList><hp:cellAddr colAddr="%d" rowAddr="%d"/><hp:cellSpan colSpan="%d" rowSpan="%d"/><hp:cellSz width="%d" height="1400"/>'
            '<hp:cellMargin left="141" right="141" top="141" bottom="141"/></hp:tc>' % (fill, "".join(lines) or line(""), c, r, cs, rs, width))


def table(nr, nc, *rows):
    return ('<hp:p id="1" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:tbl id="1" rowCnt="%d" colCnt="%d" borderFillIDRef="1"><hp:sz width="48000" height="3000"/><hp:pos treatAsChar="1"/>%s'
            '</hp:tbl></hp:run></hp:p>' % (nr, nc, "".join("<hp:tr>%s</hp:tr>" % "".join(r) for r in rows)))


def shape(kind, *inner, fill=None):
    brush = '<hc:fillBrush><hc:winBrush faceColor="%s" hatchColor="#000000" alpha="0"/></hc:fillBrush>' % fill if fill else ""
    text = "".join(inner) if kind == "container" else '<hp:drawText><hp:subList>%s</hp:subList></hp:drawText>' % "".join(inner) if inner else ""
    return '<hp:%s id="7"><hp:sz width="30000" height="2600"/><hp:pos treatAsChar="0"/>%s%s</hp:%s>' % (kind, brush, text, kind)


def draw(obj):
    return '<hp:p id="1" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">%s</hp:run></hp:p>' % obj


def run(data):
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "t.hwpx")
        with open(f, "wb") as fh:
            fh.write(data)
        out = os.path.join(d, "o")
        os.makedirs(out)
        with contextlib.redirect_stdout(io.StringIO()):
            convert(f, out)
        return re.sub(r"<!-- (?:page|document).*?-->\n*", "", (Path(out) / "t.md").read_text(encoding="utf8"))


def heads(md):
    return [(len(m.group(1)), m.group(2).strip()) for m in re.finditer(r"^(#{1,6})\s+(.*)$", md, re.M)]


class Files(unittest.TestCase):
    def test_undrawn_edges(self):
        row = lambda r, rank, name, tel, e: [cell(r, 1, 9000, line(rank, align="LEFT"), edge=e), cell(r, 2, 12000, line(name, align="RIGHT"), edge=e), cell(r, 3, 12000, line(tel), edge=e)]  # noqa: E731
        md = run(hwpx(line(BODY), table(2, 4, [cell(0, 0, 12000, line("담당 부서"), rs=2)] + row(0, "과장", "홍길동", "(044-000-0004)", "top"), row(1, "주무관", "김보기", "(044-000-0005)", "bottom")), line(BODY)))
        self.assertIn("<td>과장</td><td>홍길동 (044-000-0004)</td></tr>", md)
        self.assertIn("<td>주무관</td><td>김보기 (044-000-0005)</td></tr>", md)

    def test_head_table_stays_whole(self):
        md = run(hwpx(table(3, 3, [cell(0, 0, 16000, line("알림 자료", "band"), cs=2), cell(0, 2, 16000, line("(배포) 2031. 5. 6.(화)"))], [cell(1, 0, 48000, line("바로 사용"), cs=3)],
                            [cell(2, 0, 16000, line("담당")), cell(2, 1, 16000, line("가나다정책관실")), cell(2, 2, 16000, line("홍길동 서기관"))]),
                      line("새로운 제도를 시작한다", "big", "CENTER"), line(BODY), line(BODY), line(BODY)))
        self.assertEqual(md.count("<table"), 1)
        self.assertIn('<td colspan="3">바로 사용</td>', md)

    def test_banner_with_note(self):
        ban = table(1, 2, [cell(0, 0, 6000, line("붙임 2", "white", "CENTER"), edge="dark"), cell(0, 1, 42000, line("지점별 월 기록 현황", "band"), line("* 십 년 넘게 관측한 곳", "note"))])
        md = run(hwpx(line("시월의 날씨를 정리했다", "big", "CENTER"), line(BODY), line(BODY), ban, line(BODY), line(BODY)))
        self.assertIn((2, "붙임 2 지점별 월 기록 현황"), heads(md))
        self.assertIn("십 년 넘게 관측한 곳", md)
        self.assertNotIn("십 년", " ".join(t for _, t in heads(md)))

    def test_white_text(self):
        md = run(hwpx(line(BODY), table(2, 2, [cell(0, 0, 9000, line("보이는 말", "white"), edge="dark"), cell(0, 1, 30000, line("값"))], [cell(1, 0, 9000, line("둘째")), cell(1, 1, 30000, line("값"))]),
                      line("숨은 말", "white"), line(BODY)))
        self.assertIn("보이는 말", md)
        self.assertNotIn("숨은 말", md)

    def test_white_text_in_drawings(self):
        dark = "#00468C"
        md = run(hwpx(line(BODY), draw(shape("rect", line("가운데 네모", "white"), fill=dark)), draw(shape("ellipse", line("둥근 표지", "white"), fill=dark)),
                      draw(shape("container", shape("rect", fill=dark), shape("rect", line("묶인 글자", "white")))), draw(shape("container", shape("container", shape("rect", line("안쪽 묶음", "white"), fill=dark)))),
                      table(1, 2, [cell(0, 0, 9000, draw(shape("rect", line("칸 안의 틀", "white"))), edge="dark"), cell(0, 1, 30000, line("값"))]),
                      draw(shape("rect", line("숨은 틀", "white"))), draw(shape("rect", line("흰 바탕", "white"), fill="#FFFFFF")), line(BODY)))
        for t in ("가운데 네모", "둥근 표지", "묶인 글자", "안쪽 묶음", "칸 안의 틀"):
            self.assertIn(t, md)
        for t in ("숨은 틀", "흰 바탕"):
            self.assertNotIn(t, md)

    def test_official_letter(self):
        md = run(hwpx(line("가나다시", "big", "CENTER"), line("수신  각 부서의 장"), line("(경유)"), line("제목  겨울철 시설 점검 계획 알림"), line("1. 관련: 시설과-321(2031. 5. 6.)"),
                      line("2. 겨울철 시설을 아래와 같이 점검하오니 협조하여 주시기 바랍니다.  끝."), line("가 나 다 시 장", "big", "CENTER"), line("기안자 홍길동 검토자 김보기 결재자 이보기", "note"),
                      line("시행 시설과-322 (2031. 5. 7.)", "note")))
        self.assertEqual(heads(md), [(1, "제목 겨울철 시설 점검 계획 알림")])
        self.assertIn("가 나 다 시 장", md)

    def test_table_names(self):
        t = table(2, 2, [cell(0, 0, 24000, line("구분")), cell(0, 1, 24000, line("금액"))], [cell(1, 0, 24000, line("시설비")), cell(1, 1, 24000, line("120"))])
        doc = lambda text, align: heads(run(hwpx(line("새로운 제도를 시작한다", "big", "CENTER"), line("1. 추진 배경", "band"), line(BODY), line(text, "bold", align), t, line(BODY), line("2. 향후 계획", "band"), line(BODY))))  # noqa: E731
        rest = ["새로운 제도를 시작한다", "1. 추진 배경", "2. 향후 계획"]
        self.assertEqual([x for _, x in doc("[ 항목별 소요 예산 ]", "CENTER")], rest)
        self.assertEqual([x for _, x in doc("【 항목별 소요 예산 】", "CENTER")], rest)
        for text, align in (("[ 항목별 소요 예산 ]", "LEFT"), ("[별표 1] 항목별 소요 예산", "CENTER"), ("< 항목별 소요 예산 >", "CENTER")):
            self.assertIn(text, [x for _, x in doc(text, align)])

    def test_raised_item(self):
        CHAR["raised"] = (1550, 1, "#000000")
        try:
            md = run(hwpx(line("새로운 제도를 시작한다", "big", "CENTER"), line("□ 현황", "band", "LEFT"), line("○ 전체 이용자 가운데 절반이 이 제도를 알고 있음"), line("○ 처리하는 기간은 해마다 줄어들고 있음"),
                          line("○ 다른 지역 사례", "raised", "LEFT"), line("- 이웃 도시는 네 해 전부터 전산 대장을 쓰고 있음"), line("□ 대책", "band", "LEFT"), line("○ 새 대장을 만들어 모든 부서가 함께 쓰도록 함")))
        finally:
            del CHAR["raised"]
        self.assertEqual(heads(md), [(1, "새로운 제도를 시작한다"), (2, "□ 현황"), (3, "○ 다른 지역 사례"), (2, "□ 대책")])

    def test_large_contents_lines(self):
        md = run(hwpx(line("보고서의 제목", "big", "CENTER"), line("목 차", "band", "CENTER", 1), line("Ⅰ. 추진 배경 1", "band", "CENTER"), line("Ⅱ. 앞으로의 과제 4", "band", "CENTER"),
                      line("Ⅰ. 추진 배경", "band", brk=1), line(BODY), line("Ⅱ. 앞으로의 과제", "band"), line(BODY)))
        self.assertNotRegex(md, r"추진 배경 1.*앞으로의 과제 4")
        self.assertEqual([t for _, t in heads(md) if "과제" in t], ["Ⅱ. 앞으로의 과제"])

    def test_list_under_lower_mark(self):
        md = run(hwpx(line("정책 토론회를 열었다", "big", "CENTER"), line("ㅇ 첫째 동그라미 줄은 토론회의 취지를 두 줄로 설명한다."), line("ㅇ 둘째 동그라미 줄은 참석한 사람들을 두 줄로 설명한다."),
                      line("□ 네모 줄은 앞으로의 일정을 두 줄에 걸쳐 설명한다."), line("ㅇ 셋째 동그라미 줄은 네모 줄의 내용을 풀어서 설명한다.")))
        self.assertRegex(md, r"(?m)^- 네모 줄은")
        self.assertRegex(md, r"(?m)^ {2,}- 셋째 동그라미")


def tc(text, w=10000, al="LEFT", bv=(False,) * 4, r=0, c=0, cs=1, rs=1, size=10.0, **more):
    ps = [{"t": "p", "text": t, "pinfo": {"align": al, "left": 0, "right": 0, "segs": [(t, size, 100, 0)]}} for t in text.split("|")] if text else []
    return dict({"r": r, "c": c, "rs": rs, "cs": cs, "w": w, "pad": (0, 0), "bv": bv, "kids": ps}, **more)


class CellGaps(unittest.TestCase):
    def pair(self, left, right):
        cellgap.mark([[left, right]], lambda pi: pi["segs"])
        return cellgap.one_text([(left, right)])

    def test_one_text_or_two(self):
        self.assertIs(self.pair(tc("홍길동", al="RIGHT"), tc("(02-000-0006)", c=1)), True)
        self.assertIs(self.pair(tc("과장", al="RIGHT"), tc("홍길동", al="RIGHT", c=1)), False)
        self.assertIs(self.pair(tc("홍길동", al="RIGHT", tint="#EEE"), tc("(02)", c=1)), False)
        self.assertIsNone(self.pair(tc("홍길동", al="RIGHT", bv=(False, True, False, False)), tc("(02)", c=1)))

    def test_ink(self):
        before, width, after, size = cellgap.ink([(" 가나 ", 10.0, 100, 0)])
        self.assertEqual((before, width, after, size), (500.0, 2000.0, 500.0, 1000.0))
        self.assertIsNone(cellgap.ink([("가\t나", 10.0, 100, 0)]))
        self.assertIsNone(cellgap.ink([("   ", 10.0, 100, 0)]))

    def test_shared_edge(self):
        a, b = tc("가", bv=(True, False, True, True)), tc("나", c=1, bv=(True, True, True, True))
        cellgap.share_edges([[a, b]])
        self.assertTrue(a["bv"][1])

    def test_narrow_gap_column(self):
        self.assertTrue(cellgap.too_narrow([tc("", w=600, rs=3)], 6))
        self.assertFalse(cellgap.too_narrow([tc("", w=1500, rs=3)], 6))
        self.assertFalse(cellgap.too_narrow([tc("", w=600)], 6))

    def test_join_lines(self):
        ks = cellgap.join_lines([tc("홍길동|김보기"), tc("(02-1)|(02-2)")])
        self.assertEqual([k["text"] for k in ks], ["홍길동 (02-1)", "김보기 (02-2)"])
        self.assertIsNone(cellgap.join_lines([tc("홍길동|김보기"), tc("(02-1)")]))

    def test_rows_without_a_line(self):
        side, no = (True, True, True, False), (True, True, False, True)
        rows = [[tc("접수", bv=side), tc("삼월", c=1, bv=side)], [tc("심사", r=1, bv=no), tc("사월", r=1, c=1, bv=no)]]
        self.assertEqual(cellgap.own_rows(rows, 2), {1: 0})
        rows = [[tc("매출", bv=side), tc("1,234", c=1, bv=side)], [tc("(비중)", r=1, bv=no), tc("(12.3%)", r=1, c=1, bv=no)]]
        self.assertEqual(cellgap.own_rows(rows, 2), {})


def h(level, text, size=15.0, bold=True, font="바탕", page=None, **more):
    return dict({"t": "p", "role": "heading", "level": level, "text": text, "style": {"size": size, "bold": bold, "font": font}, "page": page}, **more)


def p(text, size=15.0, bold=False, font="바탕", page=None, left=0, align="JUSTIFY", **more):
    return dict({"t": "p", "role": "paragraph", "text": text, "style": {"size": size, "bold": bold, "font": font}, "page": page, "pinfo": {"align": align, "left": left, "indent": 0}}, **more)


def setlv(b, lv, rule, **kw):
    b["role"], b["level"] = "heading", lv


class Levels(unittest.TestCase):
    def levels(self, rule, hs, *args):
        rule(hs, *args, setlv)
        return [b["level"] for b in hs]

    def test_marker(self):
        for text, want in (("Ⅱ. 추진 배경", ("rom", 2)), ("3. 일정", ("1.", 3)), ("다. 방법", ("ga.", 3)), ("제2장 총칙", ("chapter", 2)), ("④ 신고", ("\u2460", 4)), ("[붙임 3] 서식", ("annex<", 3)),
                           ("참고2 통계", ("annex", 2)), ("□ 개요", ("□", None)), ("< 현황 >", ("<", None)), ("2 새로운 과제", ("1", 2)), ("3월 행사", (None, None)), ("새로운 과제", (None, None))):
            self.assertEqual(hwplevel.marker(text), want, text)

    def test_section_number(self):
        self.assertTrue(all(hwplevel.section_number(t) for t in ("Ⅱ. 앞으로의 과제", "2. 일정", "제3장 벌칙", "② 신고")))
        self.assertFalse(any(hwplevel.section_number(t) for t in ("10월의 정원 식물", "3 새 과제", "참고 2 통계", "앞으로의 과제")))

    def test_same_look_same_level(self):
        self.assertEqual(self.levels(hwplevel.rule_samelook, [h(1, "제목", 26), h(2, "□ 배경"), h(4, "□ 내용"), h(5, "○ 세부")]), [1, 2, 2, 3])

    def test_larger_title_between_keeps_the_part(self):
        self.assertEqual(self.levels(hwplevel.rule_samelook, [h(2, "□ 배경"), h(3, "둘째 문서", 22), h(4, "□ 내용")]), [2, 3, 4])

    def test_contents_label_holds_no_section(self):
        self.assertEqual(self.levels(hwplevel.rule_contents, [h(1, "제목", 26), h(2, "목 차"), h(3, "Ⅰ. 배경"), h(4, "1. 현황")]), [1, 2, 2, 3])

    def test_title_right_below_a_title(self):
        a, b, c, d = h(2, "1. 배경", 16), h(2, "□ 현황"), h(2, "□ 문제"), h(2, "2. 계획", 16)
        self.assertEqual(self.levels(hwplevel.rule_holds, [a, b, c, d], [a, b, p(BODY), c, p(BODY), d, p(BODY)]), [2, 3, 3, 2])

    def test_plain_title_below_a_number(self):
        a, b, c, d = h(2, "2. 부문별 동향"), h(2, "국내 부문"), h(2, "국외 부문"), h(2, "3. 전망")
        self.assertEqual(self.levels(hwplevel.rule_holds, [a, b, c, d], [a, b, p(BODY), c, p(BODY), d, p(BODY)]), [2, 3, 3, 2])

    def test_next_number(self):
        self.assertEqual(self.levels(hwplevel.rule_nextnumber, [h(2, "앞"), h(3, "1. 배경"), h(4, "□ 가"), h(2, "2. 계획")]), [2, 3, 4, 3])
        self.assertEqual(self.levels(hwplevel.rule_nextnumber, [h(2, "1. 배경"), h(3, "□ 가"), h(3, "2. 계획"), h(4, "□ 나")]), [2, 3, 2, 3])
        self.assertEqual(self.levels(hwplevel.rule_nextnumber, [h(3, "1. 배경"), h(5, "2. 계획", 18), h(3, "3. 전망")]), [3, 3, 3])

    def test_annex_series(self):
        self.assertEqual(self.levels(hwplevel.rule_labels, [h(2, "붙임 1 개요", 17), h(3, "□ 일시"), h(3, "붙임 2 사진", 15), h(4, "□ 행사")]), [2, 3, 2, 3])

    def test_boxed_title(self):
        self.assertEqual(self.levels(hwplevel.rule_titlebox, [h(1, "기관 이름"), h(2, "상자 안의 제목", 26, _tabtitle=True), h(3, "1. 배경"), h(1, "붙임 자료")]), [2, 1, 2, 2])

    def test_table_name_holds_only_its_table(self):
        a, b, c, t = h(2, "Ⅰ. 현황", 17), h(3, "< 권역별 현황 >", 12), h(4, "Ⅱ. 계획", 17), {"t": "table", "rows": []}
        bl = [a, p(BODY), b, p("(단위: 건)", 10), t, p(BODY), c, p(BODY)]
        self.assertEqual(self.levels(hwplevel.rule_tablenames, [a, b, c], bl), [2, 3, 3])
        a, b, c = h(2, "Ⅰ. 현황", 17), h(3, "권역별 현황", 17), h(4, "□ 가 권역", 15)
        self.assertEqual(self.levels(hwplevel.rule_tablenames, [a, b, c], [a, b, t, c, p(BODY)]), [2, 3, 4])

    def test_last_annexes(self):
        hs = [h(1, "제목", 26, page=1), h(2, "Ⅰ. 배경", page=1), h(3, "1. 현황", page=2), h(4, "참고 1 통계", page=3), h(5, "□ 연도별", page=3), h(4, "참고 2 사진", page=4)]
        self.assertEqual(self.levels(hwplevel.rule_lastannex, hs, hs), [1, 2, 3, 2, 3, 2])
        hs = [h(1, "제목", 26, page=1), h(2, "Ⅰ. 배경", page=1), h(4, "참고 1 통계", page=2), h(2, "Ⅱ. 계획", page=3)]
        self.assertEqual(self.levels(hwplevel.rule_lastannex, hs, hs), [1, 2, 4, 2])
        hs = [h(1, "제목", 26, page=1), h(2, "표 모음", 18, page=1), h(3, "부록 1 조사 개요", page=2), h(3, "부록 2 분류 이름", page=2), h(3, "부록 3 대상 기준", page=3)]
        self.assertEqual(self.levels(hwplevel.rule_lastannex, hs, hs), [1, 2, 3, 3, 3])
        hs[3]["page"], hs[4]["page"] = 3, 4
        self.assertEqual(self.levels(hwplevel.rule_lastannex, hs, hs), [1, 2, 2, 2, 2])


class Front(unittest.TestCase):
    def test_contents_over_two_pages(self):
        bl = [p("목 차", page=2), p("Ⅰ. 개요 1", page=2), p("Ⅱ. 유형별 지침", page=2), p("1. 첫째 유형 6", page=2), p("2. 둘째 유형", page=3), p("2.1. 화면 17", page=3), p("(참고) 제재 사항 46", page=3),
              p("Ⅰ. 개요", page=4), p(BODY, page=4)]
        hwpfront.contents(hwpfront._lines(bl))
        self.assertEqual([bool(b.get("toc_line")) for b in bl], [False] + [True] * 6 + [False, False])

    def test_cover(self):
        bl = [p("지역 활력 방안", 38, page=1), p("2031. 3.", 22, page=1), p("가나다부", 26, page=1), p(BODY, page=2)]
        hwpfront.covers(hwpfront._lines(bl), 15.0)
        self.assertEqual([bool(b.get("_cover")) for b in bl], [False, True, True, False])

    def test_subtitle(self):
        t, s, x = p("큰 제목 한 줄", 26, True, page=1, align="CENTER"), p("작은 제목이 뒤따른다", 18, True, page=1, align="CENTER"), p("Ⅰ. 배경", 17, True, page=2)
        self.assertEqual(hwpfront.subtitles([t, s, x], [t, s, p(BODY, page=1), x, p(BODY, page=2)], {}, 15.0), [s])


class Looks(unittest.TestCase):
    def test_words_outside_brackets_give_the_type(self):
        look = {1: (17.0, True), 2: (12.0, False), 3: (17.0, True)}.get
        self.assertEqual(hwplook.main_shape([("□ 채권", 1), ("(Contingent Bond) ", 2), ("관련", 3)], look), 1)
        self.assertEqual(hwplook.main_shape([("일정", 1), ("   * 바뀔 수 있음", 2)], look), 1)
        self.assertIsNone(hwplook.main_shape([("  ", 1)], look))

    def test_note_behind_a_title(self):
        self.assertEqual(hwplook.bare("제8장 정기적금 <신설 2031.9.1.>"), "제8장 정기적금")
        self.assertEqual(hwplook.bare("세부 일정(안)"), "세부 일정")
        self.assertEqual(hwplook.bare("< 추진 현황 >"), "< 추진 현황 >")

    def test_heavy_face(self):
        self.assertTrue(hwplook.weight({"font": "HY헤드라인M", "size": 15.0}).get("bold"))
        self.assertFalse(hwplook.weight({"font": "휴먼명조", "size": 15.0}).get("bold"))

    def test_glyphs_there_and_back(self):
        bl = [p("▢ 상자"), p("⬝ 다른 것"), p("▴하나 ▴둘")]
        hwplook.read_glyphs(bl)
        self.assertEqual([b["text"] for b in bl], ["□ 상자", "⬝ 다른 것", "▴하나 ▴둘"])
        hwplook.write_glyphs(bl)
        self.assertEqual(bl[0]["text"], "▢ 상자")

    def test_bands(self):
        self.assertEqual(hwpband.of_row(["1", "추진 배경"]), "title")
        self.assertEqual(hwpband.of_row(["목표", "모두가 함께하는 사회"]), "label")
        self.assertEqual(hwpband.of_row(["접수", "심사", "발표"]), "row")
        self.assertIsNone(hwpband.of_row(["붙임", "행사 개요"]))
        self.assertEqual(hwpband.of_box("Ⅰ. 추진 배경"), "title")
        self.assertIsNone(hwpband.of_box("행사 개요"))
        self.assertTrue(hwpband.of_card(["", "가나다부 대변인", ""]))

    def test_band_with_more_lines(self):
        above, title, below = hwpband.with_note([p("질문4", 17)], [p("새 품종이 다른 버섯보다", 17), p("나은 점은 무엇인가요?", 17), p("- 농업 연구소 -", 12)])
        self.assertEqual((above, title["text"], [b["text"] for b in below]), ([], "새 품종이 다른 버섯보다 나은 점은 무엇인가요?", ["- 농업 연구소 -"]))
        self.assertIsNone(hwpband.with_note([p("목표", 17)], [p("첫째 줄", 17), p("둘째 줄", 17)]))
        self.assertIsNone(hwpband.with_note([p("1", 17)], [p(BODY * 2, 15), p(BODY, 15)]))

    def test_sentences_in_brackets(self):
        self.assertTrue(structure._brk_sentence("< 장관이 현장을 둘러보고 있다. >"))
        self.assertFalse(structure._brk_sentence("< 연도별 추진 현황 >"))


class Classes(unittest.TestCase):
    def test_speech_in_title_type(self):
        speech = [p("줄 %d 여러분 반갑습니다" % i, 20, True) for i in range(6)]
        t = p("큰 제목", 26, True)
        self.assertEqual(hwpclass.running([t] + speech, [t] + speech, lambda b: None), speech)

    def test_speech_broken_into_lines(self):
        t = p("인사말씀", 20, True)
        lines = ["오늘 이 자리에 모이신", "연구자 여러분께", "깊이 감사드립니다.", "우리 연구소는 지난 한 해", "새 품종 열 가지를", "세상에 내놓았습니다.",
                 "앞으로도 농가와 함께", "오래 이어 갈 수 있는", "연구를 하겠습니다.", "여러분의 도움이", "무엇보다 필요한 때에", "힘을 모아 주십시오."]
        speech = [p(x, bold=i % 3 == 1) for i, x in enumerate(lines)]
        bold = speech[1::3]
        self.assertEqual(hwpclass.running([t] + speech, [t] + bold, lambda b: None), bold)
        self.assertEqual(hwpclass.running([t] + speech, [t] + bold, lambda b: None, False), [])

    def test_bold_titles_over_sentences_stay(self):
        titles = [p(x, bold=True) for x in ("추진 배경", "조사 결과", "앞으로의 계획", "참고 사항")]
        report = [x for t in titles for x in (t, p(BODY), p(BODY))]
        self.assertEqual(hwpclass.running(report, titles, lambda b: None), [])
        told = [p("조사는 올해 끝났습니다.", bold=True) for _ in range(5)]
        self.assertEqual(hwpclass.running(report + [x for t in told for x in (t, p("□ 항목"))], titles, lambda b: None), [])

    def test_marked_lines_stand_for_themselves(self):
        asked = [p("Q%d. 언제부터 시작합니다" % i, bold=True) for i in range(1, 6)]
        ringed = [p(chr(0xf0289) + chr(0xf0294 + i) + " 등록과 조사", bold=True) for i in range(5)]
        for run in (asked, ringed):
            self.assertEqual(hwpclass.running([x for b in run for x in (b, p("세부 내용은 붙임과 같음"))], run, lambda b: None), [])

    def test_numbers_in_a_row_are_a_list(self):
        run = [p("%d. 첫 항목은 짧다" % i, bold=True) for i in range(1, 4)]
        self.assertEqual(hwpclass.items(run, list(run), lambda b: None, "□"), run)
        apart = [x for b in (p("%d. 제목은 내용을 가진다" % i, bold=True) for i in range(1, 4)) for x in (b, p(BODY))]
        self.assertEqual(hwpclass.items(apart, apart[::2], lambda b: None, "□"), [])

    def test_closing_line(self):
        t, c, d = p("회의록", 20, True), p("위와 같이 회의 결과를 기록함.", 17), p("2031. 7. 5.", 17)
        self.assertEqual(hwpclass.closing([t, p(BODY), c, d], [t, c]), [c])
        self.assertEqual(hwpclass.closing([t, p(BODY), c, d, p("기록자 홍길동")], [t, c]), [c])
        self.assertEqual(hwpclass.closing([t, p(BODY), c, d, p(BODY + BODY)], [t, c]), [])
        self.assertEqual(hwpclass.closing([t, d], [t]), [])

    def test_same_mark_same_class(self):
        a, b, c = h(2, "□ 추진 배경", bold=False), p("□ 분과: 세 곳"), h(2, "□ 향후 계획", bold=False)
        bl = [a, p("ㅇ 배경 설명"), b, p("ㅇ 분과 설명"), c, p("ㅇ 계획 설명")]
        self.assertEqual(hwpclass.same_class(bl, lambda x: 0, structure.BULLET_RE, structure.TOP_BULLETS, setlv), 1)
        self.assertEqual((b["role"], b["level"]), ("heading", 2))

    def test_same_numbering_same_class(self):
        a, b, c = h(2, "1. 추진 배경"), p("2. 두 줄에 걸친 아주 긴 제목으로서 앞뒤의 번호와 같은 모양으로 적힌 제목", bold=True), h(2, "3. 향후 계획")
        bl = [a, p(BODY), b, p(BODY), c, p(BODY)]
        self.assertEqual(hwpclass.same_number(bl, lambda x: 0, setlv), 1)
        self.assertEqual((b["role"], b["level"]), ("heading", 2))


class Drawings(unittest.TestCase):
    def record(self, w=48000, h=3400, fill=None):
        d = b"cer$" + struct.pack("<iiHHIIIIIhii", 0, 0, 0, 1, w, h, w, h, 0, 0, 0, 0) + struct.pack("<H", 1) + bytes(48 + 96) + bytes(13)
        return d + (struct.pack("<II", 1, fill) if fill is not None else struct.pack("<II", 0, 0))

    def test_ground(self):
        self.assertEqual([hwp5._shape_ground(self.record(fill=f)) for f in (0x8C4600, 0xFFFFFF, None)], [True, False, None])
        self.assertIsNone(hwp5._shape_ground(b"cer$"))

    def test_title_on_a_strip(self):
        box = lambda *t: [{"t": "figure"}] + [{"t": "box", "kids": [p(x)]} for x in t]  # noqa: E731
        self.assertTrue(hwp5._strip(self.record(), box("Ⅰ. 주요 현황"), 595.0))
        self.assertFalse(hwp5._strip(self.record(w=12000), box("이름표"), 595.0))
        self.assertFalse(hwp5._strip(self.record(h=20000), box("표지의 큰 제목"), 595.0))
        self.assertFalse(hwp5._strip(self.record(), box("왼쪽 그림의 이름", "오른쪽 그림의 이름"), 595.0))
        k = box("Ⅱ", "유의 사항")
        self.assertTrue(hwp5._strip(self.record(), k, 595.0))
        self.assertEqual([x["text"] for b in k for x in b.get("kids", [])], ["Ⅱ 유의 사항"])


class Lists(unittest.TestCase):
    def item(self, text, level, left=0):
        return p(text, left=left, list={"level": level, "ordered": False, "marker": text[0]})

    def relevel(self, *items):
        hwplist.relevel(list(items), 1.0)
        return [b["list"]["level"] for b in items]

    def test_box_after_circles(self):
        self.assertEqual(self.relevel(self.item("ㅇ 가", 0), self.item("- 나", 1), self.item("□ 다", 2), self.item("ㅇ 라", 0)), [0, 1, 0, 1])

    def test_no_box_above_the_run_yet(self):
        self.assertEqual(self.relevel(self.item("ㅇ 가", 1), self.item("* 나", 2), self.item("- 다", 3)), [1, 2, 2])

    def test_right_order_is_left_alone(self):
        self.assertEqual(self.relevel(self.item("ㅇ 가", 0), self.item("- 나", 1), self.item("ㅇ 다", 0)), [0, 1, 0])

    def test_box_printed_further_right_belongs_to_the_circle(self):
        self.assertEqual(self.relevel(self.item("ㅇ 가", 0), self.item("□ 나", 1, left=2000), self.item("□ 다", 1, left=2000)), [0, 1, 1])


if __name__ == "__main__":
    unittest.main()

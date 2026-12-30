"""Official letter form."""
import contextlib
import io
import os
import re
import tempfile
import unittest
import zipfile

os.environ.setdefault("ATPARSER_HEADING_MODEL", "off")
from atparser.convert import convert  # noqa: E402

W = 'xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"'
R = "http://schemas.openxmlformats.org/package/2006/relationships"


def p(t, sz=22, b=False, c=False):
    return '<w:p>%s<w:r><w:rPr>%s<w:sz w:val="%d"/></w:rPr><w:t xml:space="preserve">%s</w:t></w:r></w:p>' % ('<w:pPr><w:jc w:val="center"/></w:pPr>' if c else "", "<w:b/>" if b else "", sz, t)


def heads(*body):
    with tempfile.TemporaryDirectory() as d:
        f = os.path.join(d, "t.docx")
        with zipfile.ZipFile(f, "w") as z:
            z.writestr("[Content_Types].xml", '<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>'
                       '<Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>')
            z.writestr("_rels/.rels", '<?xml version="1.0"?><Relationships xmlns="%s"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>' % R)
            z.writestr("word/document.xml", '<?xml version="1.0" encoding="UTF-8"?><w:document %s><w:body>%s</w:body></w:document>' % (W, "".join(body)))
        with contextlib.redirect_stdout(io.StringIO()):
            convert(f, os.path.join(d, "o"))
        with open(os.path.join(d, "o", "t.md"), encoding="utf8") as fh:
            return [m.group(1).strip() for m in re.finditer(r"^#{1,6}\s+(.*)$", fh.read(), re.M)]


def letter(subject):
    return [p("가나다시", 40, True, True), p("수신  각 부서의 장"), p("(경유)"), p(subject), p("1. 관련: 시설과-321(2031. 5. 6.)"), p("2. 겨울철 시설을 아래와 같이 점검하오니 협조하여 주시기 바랍니다.  끝."),
            p("가 나 다 시 장", 40, True, True), p("기안자 홍길동 검토자 김보기 결재자 이보기", 18), p("시행 시설과-322 (2031. 5. 7.) 접수", 18)]


class Letter(unittest.TestCase):
    def test_subject_is_the_title(self):
        self.assertEqual(heads(*letter("제목  겨울철 시설 점검 계획 알림")), ["제목 겨울철 시설 점검 계획 알림"])

    def test_without_a_subject_line_nothing_changes(self):
        h = heads(*letter("겨울철 시설 점검 계획 알림"))
        self.assertIn("가나다시", h)


if __name__ == "__main__":
    unittest.main()

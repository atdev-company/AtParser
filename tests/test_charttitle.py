"""Titles of charts where pictures are read."""
import io
import tempfile
import unittest
import zipfile
from pathlib import Path

from atparser import figvlm
from atparser.convert import _native

C = 'xmlns:c="http://schemas.openxmlformats.org/drawingml/2006/chart" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"'
TEXT = '<c:tx><c:rich><a:p><a:r><a:t>%s</a:t></a:r></a:p></c:rich></c:tx>'
CHART = (f'<c:chartSpace {C}><c:chart><c:title>{TEXT % "Visits per year"}</c:title><c:plotArea><c:barChart><c:ser><c:cat><c:strRef><c:strCache><c:pt idx="0"><c:v>2019</c:v></c:pt><c:pt idx="1"><c:v>2020</c:v></c:pt>'
         '</c:strCache></c:strRef></c:cat><c:val><c:numRef><c:numCache><c:pt idx="0"><c:v>135</c:v></c:pt><c:pt idx="1"><c:v>118</c:v></c:pt></c:numCache></c:numRef></c:val></c:ser></c:barChart>'
         f'<c:valAx><c:title>{TEXT % "in thousands"}</c:title></c:valAx></c:plotArea></c:chart></c:chartSpace>')
P = 'xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"'
SECTION = (f'<hs:sec {P}><hp:p><hp:run><hp:t>The first paragraph of the text.</hp:t></hp:run></hp:p><hp:p><hp:run><hp:switch><hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/ooxmlchart">'
           '<hp:chart chartIDRef="Chart/chart1.xml"/></hp:case><hp:default><hp:ole binaryItemIDRef="ole1"/></hp:default></hp:switch></hp:run></hp:p>'
           '<hp:p><hp:run><hp:t>The last paragraph of the text.</hp:t></hp:run></hp:p></hs:sec>')
O = " ".join(f'xmlns:{k}="urn:oasis:names:tc:opendocument:xmlns:{v}:1.0"' for k, v in (("office", "office"), ("text", "text"), ("draw", "drawing"), ("svg", "svg-compatible"), ("chart", "chart"), ("table", "table")))
OCHART = (f'<office:document-content {O}><office:body><office:chart><chart:chart chart:class="chart:bar"><chart:title><text:p>Visits per year</text:p></chart:title><chart:plot-area>'
          '<chart:axis chart:dimension="y"><chart:title><text:p>in thousands</text:p></chart:title></chart:axis></chart:plot-area><table:table table:name="t"><table:table-rows>'
          + "".join(f'<table:table-row><table:table-cell office:value-type="string"><text:p>{a}</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="{b}"><text:p>{b}</text:p></table:table-cell></table:table-row>'
                    for a, b in (("2019", 135), ("2020", 118))) + '</table:table-rows></table:table></chart:chart></office:chart></office:body></office:document-content>')
OTEXT = (f'<office:document-content {O} xmlns:xlink="http://www.w3.org/1999/xlink"><office:body><office:text><text:p>The first paragraph of the text.</text:p>'
         '<text:p><draw:frame svg:width="10cm" svg:height="6cm"><draw:object xlink:href="./Object 1"/></draw:frame></text:p><text:p>The last paragraph of the text.</text:p></office:text></office:body></office:document-content>')
FILES = {"hwpx": {"mimetype": "application/hwp+zip", "Contents/header.xml": '<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"/>', "Contents/section0.xml": SECTION, "Chart/chart1.xml": CHART},
         "odt": {"mimetype": "application/vnd.oasis.opendocument.text", "content.xml": OTEXT, "Object 1/content.xml": OCHART}}


def lines(fmt, read=True):
    data = io.BytesIO()
    with zipfile.ZipFile(data, "w") as z:
        for name, text in FILES[fmt].items():
            z.writestr(name, text)
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / f"a.{fmt}"
        path.write_bytes(data.getvalue())
        token = figvlm.media.set({} if read else None)
        try:
            _native(str(path), t, str(Path(t) / "marked"), fmt, {}, None, None, False)
        finally:
            figvlm.media.reset(token)
        return [x for x in next(Path(t).rglob("*.md")).read_text(encoding="utf-8").splitlines() if x.strip()]


class ChartTitles(unittest.TestCase):
    def test_title_and_axis_title_stand_before_the_chart(self):
        for fmt in FILES:
            with self.subTest(fmt):
                got = lines(fmt)
                k = got.index("Visits per year")
                self.assertEqual(got[k - 1:k + 2], ["The first paragraph of the text.", "Visits per year", "in thousands"])
                self.assertRegex(got[k + 2], r'^<figure data-kind="chart"[^>]*></figure>$')
                self.assertTrue(all(any(v in x for x in got[k + 3:]) for v in ("2019", "135", "2020", "118")))
                self.assertEqual("\n".join(got).count("Visits per year"), 1)
                self.assertEqual(got[-1], "The last paragraph of the text.")

    def test_the_parser_alone_is_as_before(self):
        self.assertFalse(any("Visits" in x or "135" in x for x in lines("hwpx", False)))
        self.assertTrue(any(x.startswith("<figure") and "Visits per year" in x for x in lines("odt", False)))


if __name__ == "__main__":
    unittest.main()

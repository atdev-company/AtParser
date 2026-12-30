"""Low pictures of Hangul files."""
import os
from unittest import mock
import tempfile
import unittest
import zipfile
from pathlib import Path

from atparser import figvlm
from atparser.mdapi import to_markdown

P = 'xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"'


_HTML_TABLES = mock.patch.dict(os.environ, ATPARSER_TABLE_FORMAT="html")


def setUpModule():
    _HTML_TABLES.start()


def tearDownModule():
    _HTML_TABLES.stop()


def par(text):
    return f'<hp:p><hp:run><hp:t>{text}</hp:t></hp:run></hp:p>'


def pic(w, h, n=1):
    return f'<hp:p><hp:run><hp:pic><hp:sz width="{100 * w}" height="{100 * h}"/><hp:pos treatAsChar="1"/><hc:img binaryItemIDRef="image{n}"/></hp:pic></hp:run></hp:p>'


def row(*cells):
    return ('<hp:p><hp:run><hp:tbl rowCnt="1" colCnt="%d"><hp:tr>' % len(cells)
            + "".join(f'<hp:tc><hp:subList>{c}</hp:subList><hp:cellAddr colAddr="{n}" rowAddr="0"/><hp:cellSpan colSpan="1" rowSpan="1"/></hp:tc>' for n, c in enumerate(cells))
            + "</hp:tr></hp:tbl></hp:run></hp:p>")


def markdown(body, read=True):
    with tempfile.TemporaryDirectory() as t:
        path = Path(t) / "a.hwpx"
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("mimetype", "application/hwp+zip")
            z.writestr("Contents/header.xml", '<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"/>')
            z.writestr("Contents/section0.xml", f'<hs:sec {P}>{par("The first paragraph of the text.")}{body}{par("The last paragraph of the text.")}</hs:sec>')
        token = figvlm.media.set({} if read else None)
        try:
            return to_markdown(str(path))
        finally:
            figvlm.media.reset(token)


def tags(*sizes, read=True):
    return markdown("".join(pic(w, h, n) for n, (w, h) in enumerate(sizes, 1)), read).count("<figure")


class Logos(unittest.TestCase):
    def test_a_logo_is_kept_where_pictures_are_read(self):
        self.assertEqual(tags((151, 32), (59, 23)), 2)

    def test_the_head_of_a_letter_is_no_table(self):
        md = markdown(row(pic(133, 23), par("Press release"), pic(151, 32, 2)))
        self.assertEqual((md.count("<table"), md.count("<figure"), md.count("Press release")), (0, 2, 1))
        self.assertTrue(md.index("<figure") < md.index("Press release") < md.rindex("<figure"))
        self.assertIn("<table", markdown(row(par("Applied"), pic(133, 23), par("Approved"), par("Rejected"))))

    def test_bullets_and_rules_stay_out(self):
        self.assertEqual(tags((14, 12), (476, 6), (0, 30)), 0)

    def test_the_parser_alone_keeps_its_rule(self):
        self.assertEqual(tags((151, 32), (59, 23), (200, 120), read=False), 1)


if __name__ == "__main__":
    unittest.main()

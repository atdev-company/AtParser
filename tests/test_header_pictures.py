"""Pictures in headers and footers."""
import re
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
import zipfile

from atparser import figvlm
from atparser.mdapi import to_markdown

NS = " ".join(f'xmlns:{p}="urn:oasis:names:tc:opendocument:xmlns:{n}:1.0"' for p, n in (("office", "office"), ("text", "text"), ("draw", "drawing"), ("style", "style"), ("svg", "svg-compatible")))
NS += ' xmlns:xlink="http://www.w3.org/1999/xlink"'
WORDS = "The harbour was built in three steps, and each of them took a few years. " * 3


def shown(path, read):
    token = figvlm.media.set({} if read else None)
    try:
        md = to_markdown(str(path))
    finally:
        figvlm.media.reset(token)
    return [a or b for a, b in re.findall(r'data-src="(?:Pictures/|rtf:pict/)([^".]+)|^(First|Last)\b', md, re.M)]


def frame(name, height=40):
    return f'<draw:frame svg:width="120pt" svg:height="{height}pt"><draw:image xlink:href="Pictures/{name}.png"/></draw:frame>'


def odt(body, masters):
    with TemporaryDirectory() as directory:
        path = Path(directory, "a.odt")
        with zipfile.ZipFile(path, "w") as z:
            z.writestr("mimetype", "application/vnd.oasis.opendocument.text")
            z.writestr("content.xml", f'<office:document-content {NS}><office:automatic-styles><style:style style:name="P1" style:family="paragraph" style:master-page-name="Front"/>'
                       f'<style:style style:name="P2" style:family="paragraph" style:master-page-name="Annex"/></office:automatic-styles><office:body><office:text>{body}</office:text></office:body></office:document-content>')
            z.writestr("styles.xml", f'<office:document-styles {NS}><office:master-styles>{masters}</office:master-styles></office:document-styles>')
            for name in set(re.findall(r"Pictures/\w+\.png", body + masters)):
                z.writestr(name, name)
        yield path


def master(name, parts, after=""):
    after = after and f' style:next-style-name="{after}"'
    return f'<style:master-page style:name="{name}"{after}>' + "".join(f"<style:{p}><text:p>{f}</text:p></style:{p.split()[0]}>" for p, f in parts) + "</style:master-page>"


class Odt(unittest.TestCase):
    BODY = f'<text:p text:style-name="P1">First {WORDS}</text:p><text:p>{frame("chart", 200)}</text:p><text:p text:style-name="P2">Last {WORDS}</text:p>'
    MASTERS = (master("Unused", [("header", frame("nowhere"))]) + master("Front", [("header", frame("sign")), ("footer", frame("strip"))], "Rest")
               + master("Rest", [("header", frame("sign")), ("footer", frame("address") + frame("rule", 3)), ('header-left style:display="false"', frame("hidden"))])
               + master("Annex", [("header", frame("annex") + frame("chart"))]))

    def test_each_one_once_for_the_pages_in_use(self):
        for path in odt(self.BODY, self.MASTERS):
            self.assertEqual(shown(path, True), ["sign", "annex", "First", "chart", "Last", "strip", "address"])

    def test_the_parser_alone_is_as_before(self):
        for path in odt(self.BODY, self.MASTERS):
            self.assertNotIn("strip", shown(path, False))


class Rtf(unittest.TestCase):
    @staticmethod
    def pic(n):
        return r"{\pict\picwgoal3000\pichgoal900\pngblip 89504e470d0a1a0a%02x}" % n

    def shown(self, read):
        ends = lambda foot: r"{\header\pard " + self.pic(1) + r"\par}{\footer\pard {\*\shppict" + self.pic(foot) + r"}\par}"  # noqa: E731
        with TemporaryDirectory() as directory:
            path = Path(directory, "a.rtf")
            path.write_text(r"{\rtf1\ansi\sectd " + ends(2) + r"\pard First " + WORDS + r"\par\pard " + self.pic(1) + r"\par\sect\sectd " + ends(3) + r"\pard Last " + WORDS + r"\par}", encoding="ascii")
            return shown(path, read)

    def test_each_one_once_and_the_footers_behind_the_text(self):
        self.assertEqual(self.shown(True), ["1", "First", "3", "Last", "2", "5"])

    def test_the_parser_alone_is_as_before(self):
        self.assertEqual(self.shown(False), ["1", "2", "First", "3", "4", "5", "Last"])


if __name__ == "__main__":
    unittest.main()

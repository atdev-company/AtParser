"""Picture payloads of RTF files."""
import re
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from atparser.figvlm import _rtf_picts
from atparser.mdapi import to_markdown


class RtfPictures(unittest.TestCase):
    def read(self, text):
        with TemporaryDirectory() as directory:
            path = Path(directory, "pictures.rtf")
            path.write_text(text, encoding="ascii")
            return _rtf_picts(path)

    def test_nested_properties_are_not_hex_data(self):
        doc = (r"{\rtf1{\pict{\*\picprop{\sp{\sn wzDescription}{\sv \{escaped\} cafe}}"
               r"{\sp{\sn wzName}{\sv red}}}\picscalex60\picw800\pngblip "
               r"89504e47{\*\blipuid abcdef01}0d0a1a0a}}")
        self.assertEqual(self.read(doc), [b"\x89PNG\r\n\x1a\n"])

    def test_unsupported_picture_keeps_index_and_fallback_is_skipped(self):
        doc = (r"{\rtf1{\pict\macpict 00}{\nonshppict{\pict\pngblip 0001}}"
               r"{\pict\jpegblip\picw10 ffd8ffd9}}")
        self.assertEqual(self.read(doc), [None, b"\xff\xd8\xff\xd9"])

    def test_a_number_in_front_of_the_unique_id_does_not_swallow_the_picture(self):
        doc = r"{\rtf1{\pict\picw9\pngblip\bliptag-50{\*\blipuid abcdef01}89504e470d0a1a0a}}"
        self.assertEqual(self.read(doc), [b"\x89PNG\r\n\x1a\n"])


PNG = r"{\pict\picwgoal3000\pichgoal2000\pngblip 89504e470d0a1a0a}"
COPY = r"{\pict\picwgoal3000\pichgoal2000\wmetafile8 0100}"


def shape(pictures, fallback=COPY):
    return r"{\shp{\*\shpinst\shpleft0\shptop0\shpright3000\shpbottom2000{\sp{\sn shapeType}{\sv 75}}" + pictures + r"}{\shprslt\par\pard " + fallback + r"\par}}"


class FloatingPictures(unittest.TestCase):
    PIB = r"{\sp{\sn pib}{\sv " + PNG + "}}"

    def tags(self, body):
        with TemporaryDirectory() as directory:
            path = Path(directory, "a.rtf")
            path.write_text(r"{\rtf1\ansi The first paragraph of the text.\par " + body + r" The last paragraph of the text.\par}", encoding="ascii")
            return re.findall(r"rtf:pict/(\d+)", to_markdown(str(path)))

    def test_the_second_copy_is_no_picture_of_its_own(self):
        self.assertEqual(self.tags(shape(self.PIB)), ["1"])

    def test_the_numbers_go_on_behind_the_copy(self):
        self.assertEqual(self.tags(shape(self.PIB) + r"\par " + PNG + r"\par"), ["1", "3"])

    def test_a_copy_is_kept_when_the_shape_shows_no_picture(self):
        self.assertEqual(self.tags(shape("")), ["1"])
        self.assertEqual(self.tags(shape(self.PIB) + r"\par " + shape("")), ["1", "3"])

    def test_a_group_of_shapes_has_one_fallback(self):
        group = r"{\shpgrp{\*\shpinst" + shape(self.PIB).replace(COPY, "") * 2 + r"}{\shprslt\par\pard " + COPY * 2 + r"\par}}"
        self.assertEqual(self.tags(group), ["1", "2"])


if __name__ == "__main__":
    unittest.main()

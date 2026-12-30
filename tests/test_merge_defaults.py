"""Default settings of the full merge."""
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from PIL import Image

from atparser.convert import convert
from test_pipeline import Stub

TEXT = "The meeting starts at nine in the large hall."


def clean():
    return {k: v for k, v in os.environ.items() if not k.startswith("ATPARSER_PAGE_")}


class MergeDefaults(unittest.TestCase):
    def test_body_rule(self):
        code = "from atparser.mopd import core; print(core._BODY_POLICY)"
        run = lambda env: subprocess.run([sys.executable, "-B", "-c", code], env=env, capture_output=True, text=True, check=True).stdout.strip()
        self.assertEqual(run(clean()), "novel")
        self.assertEqual(run(dict(clean(), ATPARSER_PAGE_BODY="")), "")

    def readings(self, env):
        reader = Stub(f"# Notice\n\n{TEXT}")
        views, read = [], reader.read
        reader.read = lambda images: (views.extend(images), read(images))[1]
        with tempfile.TemporaryDirectory() as tmp, patch.dict(os.environ, env, clear=True):
            root = Path(tmp)
            Image.new("RGB", (300, 200), "white").save(root / "a.png")
            (root / "n.html").write_text(f'<html><body><h1>Notice</h1><p>{TEXT}</p><img src="a.png"></body></html>')
            convert(str(root / "n.html"), str(root / "out"), page_md=str(root / "p.md"), mode="page_hybrid", model=reader, log=None)
        return len(views)

    def test_pictures_are_read_on_their_own(self):
        self.assertEqual(self.readings(clean()), self.readings(dict(clean(), ATPARSER_PAGE_FALLBACK="all")))
        self.assertGreater(self.readings(clean()), self.readings(dict(clean(), ATPARSER_PAGE_FALLBACK="0")))


if __name__ == "__main__":
    unittest.main()

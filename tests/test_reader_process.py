"""Errors of the reader process."""
import shutil
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

from PIL import Image

from atparser.mopd import MOPD


class Ended(unittest.TestCase):
    def test_before_the_first_question(self):
        with tempfile.TemporaryDirectory() as t:
            (Path(t) / "model.safetensors").touch()
            model = MOPD(t, python=shutil.which("false"))
            for _ in range(2):
                model._start()
                model._worker.wait()
                self.assertRaisesRegex(RuntimeError, "worker exited", model.read, [Image.new("RGB", (8, 8))])
                self.assertIsNone(model._worker)

    def test_one_that_never_answers_is_stopped(self):
        with tempfile.TemporaryDirectory() as t, mock.patch.dict("os.environ", ATPARSER_MOPD_TIMEOUT="0.5"):
            (Path(t) / "model.safetensors").touch()
            silent = Path(t) / "python"
            silent.write_text("#!/bin/sh\nexec sleep 20\n")
            silent.chmod(0o755)
            model, start = MOPD(t, python=str(silent)), time.monotonic()
            self.assertRaisesRegex(RuntimeError, "no answer", model.read, [Image.new("RGB", (8, 8))])
            self.assertLess(time.monotonic() - start, 10)
            self.assertIsNone(model._worker)


if __name__ == "__main__":
    unittest.main()

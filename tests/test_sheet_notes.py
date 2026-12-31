"""The first line of text below a table says which workbook it is from, after every table of a sheet."""
import os
import subprocess
import sys
import tempfile
import unittest

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
sys.path.insert(0, ROOT)
from atparser import to_markdown  # noqa: E402

try:
    import openpyxl
except ImportError:
    openpyxl = None

TABLE = [["Item", "Qty", "Cost"], ["Chair", "4", "120"], ["Desk", "7", "900"], ["Lamp", "2", "40"]]
TITLE = "Harbour repair plan 2025"
MARK = "<!-- document: %s -->\n" % TITLE


@unittest.skipIf(openpyxl is None, "openpyxl")
class SheetNotes(unittest.TestCase):
    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.path = os.path.join(d.name, "b.xlsx")
        wb = openpyxl.Workbook()
        wb.remove(wb.active)
        for name, rows in (("Main", [[TITLE], [], *TABLE, [], ["All amounts exclude tax and delivery."], ["The plan was agreed in March."], [], *TABLE, [], ["Paint is bought once a year."]]),
                           ("Crew", [*TABLE, [], ["Rota changes are posted on Friday."]]),
                           ("Own", [*TABLE, [], ["The harbour repair plan 2025 is reviewed yearly."]]),
                           ("Points", [*TABLE, [], ["- first point"], ["- second point"]])):
            ws = wb.create_sheet(name)
            for row in rows:
                ws.append(row)
        wb.save(self.path)

    def check(self, md):
        for line in ("All amounts exclude tax and delivery.", "Paint is bought once a year.", "Rota changes are posted on Friday."):
            self.assertIn(MARK + line, md)
        # only the first line below a table, not a line that names the workbook, not a list
        for line in ("The plan was agreed in March.", "The harbour repair plan 2025 is reviewed yearly.", "- first point"):
            self.assertIn("\n\n" + line, md)
            self.assertNotIn("-->\n" + line, md)
            self.assertNotIn("-->\n\n" + line, md)

    def test_notes(self):
        self.check(to_markdown(self.path))

    def test_without_rust(self):
        code = "import sys; from atparser import to_markdown; sys.stdout.buffer.write(to_markdown(sys.argv[1]).encode())"
        out = subprocess.run([sys.executable, "-B", "-c", code, self.path], capture_output=True, check=True,
                             env=dict(os.environ, ATPARSER_RS_OFF="e2e", PYTHONPATH=ROOT)).stdout.decode()
        self.check(out)
        self.assertEqual(out, to_markdown(self.path))


if __name__ == "__main__":
    unittest.main()

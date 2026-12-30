"""Pages that cannot be drawn."""
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from atparser.convert import convert
from atparser.mopd import render
from test_second_look_flow import Views

WORDS = ("Harbour report of the first quarter", "Ships of the second quarter", "Cranes of the third quarter")


def pdf(*texts):
    kids = " ".join(f"{4 + 2 * i} 0 R" for i in range(len(texts)))
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", f"<< /Type /Pages /Kids [{kids}] /Count {len(texts)} >>",
               "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"]
    for i, text in enumerate(texts):
        stream = f"BT /F1 14 Tf 60 700 Td ({text}) Tj ET"
        objects += [f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents {5 + 2 * i} 0 R /Resources << /Font << /F1 3 0 R >> >> >>",
                    f"<< /Length {len(stream)} >>\nstream\n{stream}\nendstream"]
    out, at = b"%PDF-1.4\n", []
    for i, o in enumerate(objects, 1):
        at.append(len(out))
        out += f"{i} 0 obj\n{o}\nendobj\n".encode()
    table = "".join(f"{n:010d} 00000 n \n" for n in at)
    return out + f"xref\n0 {len(at) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(at) + 1} /Root 1 0 R >>\nstartxref\n{len(out)}\n%%EOF\n".encode()


class NotDrawn(unittest.TestCase):
    def convert(self, fault):
        real = subprocess.check_output

        def call(command, *args, **kw):
            fault(command)
            return real(command, *args, **kw)
        with tempfile.TemporaryDirectory() as t, patch.object(subprocess, "check_output", call):
            (Path(t) / "a.pdf").write_bytes(pdf(*WORDS))
            seen = Views("", "", lambda im: "# A stamp that only the page shows")
            doc, _, stats = convert(t + "/a.pdf", t + "/out", mode="page_hybrid", model=seen, log=None)
            return (Path(t) / "out/a.md").read_text(), stats["mopd_warnings"], seen.seen

    def test_one_page_over_the_time_limit(self):
        for page in "123":
            def fault(command):
                if command[0] == "pdftoppm" and command[command.index("-f") + 1] == page:
                    raise subprocess.TimeoutExpired(command, 120)
            out, warnings, seen = self.convert(fault)
            for words in WORDS:
                self.assertIn(words, out)
            self.assertEqual(len(seen), 2)
            self.assertTrue(any(f"Page {page} " in w for w in warnings), warnings)

    def test_a_document_that_the_printer_refuses(self):
        def fault(command):
            if command[0] == "pdfinfo":
                raise subprocess.CalledProcessError(1, command)
        out, warnings, seen = self.convert(fault)
        for words in WORDS:
            self.assertIn(words, out)
        self.assertEqual(seen, [])
        self.assertTrue(warnings)

    def test_a_missing_program_is_no_property_of_the_document(self):
        def fault(command):
            raise FileNotFoundError(2, "No such file or directory", command[0])
        self.assertRaises(FileNotFoundError, self.convert, fault)

    def test_the_numbers_of_the_other_pages_stay(self):
        real = subprocess.check_output

        def call(command, *args, **kw):
            if command[0] == "pdftoppm" and "1" == command[command.index("-f") + 1]:
                raise subprocess.CalledProcessError(99, command)
            return real(command, *args, **kw)
        with tempfile.TemporaryDirectory() as t, patch.object(subprocess, "check_output", call):
            path = Path(t) / "a.pdf"
            path.write_bytes(pdf(*WORDS))
            pages = list(render.pdf_images(path))
        self.assertIsNone(pages[0])
        self.assertEqual([p.info["hires"].page for p in pages[1:]], [2, 3])


if __name__ == "__main__":
    unittest.main()

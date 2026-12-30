"""Command line entry point."""
import argparse
import json
import os
import shutil
import sys

from .convert import convert


OLE2 = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1"


def locked(path):
    """True for an Office file (docx, xlsx, pptx) that is encrypted with a password."""
    try:
        with open(path, "rb") as f:
            if f.read(8) != OLE2:
                return False
        import olefile
        with olefile.OleFileIO(path) as o:
            return o.exists("EncryptedPackage")
    except Exception:  # only used to word an error message
        return False


def problem(a):
    """A plain sentence for arguments that cannot work, or None."""
    if not os.path.exists(a.input):
        return f"no such file: {a.input}"
    if os.path.isdir(a.input):
        return f"this is a folder, give one file: {a.input}"
    if not os.path.getsize(a.input):
        return f"the file is empty: {a.input}"
    if os.path.exists(a.out_dir) and not os.path.isdir(a.out_dir):
        return f"the output folder is a file: {a.out_dir}"
    if a.page_md and not os.path.isdir(os.path.dirname(os.path.abspath(a.page_md))):
        return f"no such folder for --page-md: {os.path.dirname(a.page_md)}"
    if locked(a.input):
        return f"the file is protected with a password: {a.input}"
    return None


def main():
    """Run the command line interface."""
    ap = argparse.ArgumentParser(prog="atparser", description="Any document -> JSON (ODL schema) + Markdown",
                                 epilog="본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.")
    ap.add_argument("input", help="the document to convert")
    ap.add_argument("out_dir", help="folder for the Markdown, the JSON and the pictures; it is made if missing")
    ap.add_argument("--page-md", help="also write a per-page markdown doc with <!-- page N --> markers to this path")
    ap.add_argument("--format", help="force the input format (default: sniffed from the content)")
    ap.add_argument("--mode", choices=("parser", "image", "page_hybrid"), default="parser",
                    help="Native parsing (default), page OCR model on pictures, or on pages with native merge")
    ap.add_argument("--model", help="page OCR model directory (or set ATPARSER_MOPD_MODEL)")
    ap.add_argument("--pdf-workers", type=int, metavar="N",
                    help="PDF: page-extraction workers (default 2 = fork for 4+ page PDFs; 1 = all in this process)")
    ap.add_argument("--table-format", choices=("auto", "html", "compact", "compact_tables"),
                    help="Markdown markup: auto (default) = compact_tables; html = every table as an HTML table; compact = tables without merged cells as pipe "
                         "tables, no white space in the others, ![alt](src) for plain pictures; compact_tables = the same without the pictures")
    ap.add_argument("--context-marks", choices=("cover", "title", "off"),
                    help="an HTML comment <!-- document: ... --> under each heading (and in the caption of long sheet tables) that names the document, the workbook or the deck, so that a section, sheet or slide "
                         "read on its own (search results, RAG chunks) says where it belongs. cover (default) = title, date, issuer, number and short lines of the first page; "
                         "title = the title only; off = none. Visible text and headings do not change")
    ap.add_argument("--debug", action="store_true", help="show the full Python error")
    a = ap.parse_args()
    bad = problem(a)
    if bad:
        raise SystemExit("atparser: " + bad)
    cfg = {k: v for k, v in (("pdf_workers", a.pdf_workers), ("table_format", a.table_format), ("context_marks", a.context_marks)) if v}
    from .convert import UnsupportedFormat
    try:
        doc, _, stats = convert(a.input, a.out_dir, page_md=a.page_md, fmt=a.format, cfg=cfg or None, mode=a.mode, model=a.model,
                                log=lambda s: print(json.dumps(s, ensure_ascii=False)))
        for w in dict.fromkeys(list(doc.get("warnings") or []) + list(stats.get("warnings") or []) + list(stats.get("mopd_warnings") or [])):
            print("atparser: warning:", w, file=sys.stderr)
    except (UnsupportedFormat, ValueError, RuntimeError) as e:
        if a.debug:
            raise
        if "Traceback" not in str(e) and "\n" not in str(e).strip():
            raise SystemExit("atparser: " + str(e).removeprefix("atparser: "))
        failed = e
    except Exception as e:
        if a.debug:
            raise
        failed = e
    else:
        return
    with open(a.input, "rb") as f:
        pdf = b"%PDF" in f.read(1024)
    if pdf and not shutil.which("pdfinfo"):
        raise SystemExit("atparser: PDF needs Poppler (pdfinfo, pdftotext). On Ubuntu: apt install poppler-utils")
    last = (str(failed).strip().splitlines() or ["no details"])[-1][:200]
    raise SystemExit(f"atparser: cannot read {a.input}. The file may be damaged or protected with a password "
                     f"({last}). Add --debug for the full error")


if __name__ == "__main__":
    main()

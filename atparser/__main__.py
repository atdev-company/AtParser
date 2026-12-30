"""Command line entry point."""
import argparse
import json

from .convert import convert


def main():
    """Run the command line interface."""
    ap = argparse.ArgumentParser(prog="python -m atparser", description="Any document -> JSON (ODL schema) + Markdown",
                                 epilog="본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.")
    ap.add_argument("input")
    ap.add_argument("out_dir")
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
    a = ap.parse_args()
    cfg = {k: v for k, v in (("pdf_workers", a.pdf_workers), ("table_format", a.table_format), ("context_marks", a.context_marks)) if v}
    from .convert import UnsupportedFormat
    try:
        convert(a.input, a.out_dir, page_md=a.page_md, fmt=a.format, cfg=cfg or None, mode=a.mode, model=a.model,
                 log=lambda s: print(json.dumps(s, ensure_ascii=False)))
    except (UnsupportedFormat, ValueError, RuntimeError) as e:
        raise SystemExit(str(e))


if __name__ == "__main__":
    main()

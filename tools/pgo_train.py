"""Converts sample documents so that an instrumented build records how the code is used (tools/pgo_profile.sh)."""
import collections
import os
import sys
import warnings

FORMATS = ("pdf", "docx", "doc", "pptx", "ppt", "xlsx", "xls", "hwp", "hwpx", "odt", "ods", "odp", "rtf", "html", "epub", "eml", "msg", "md", "txt", "csv")
PER_FORMAT = 120


def samples(folders):
    """Up to PER_FORMAT files of each format, spread evenly over what the folders hold."""
    found = collections.defaultdict(list)
    for top in folders:
        for where, _, names in os.walk(top):
            for name in names:
                ext = name.rsplit(".", 1)[-1].lower()
                if ext in FORMATS:
                    found[ext].append(os.path.join(where, name))
    for ext in FORMATS:
        files = sorted(found[ext])
        print("%-5s %d of %d" % (ext, min(len(files), PER_FORMAT), len(files)), flush=True)
        step = max(1.0, len(files) / PER_FORMAT)
        yield from (files[int(i * step)] for i in range(min(len(files), PER_FORMAT)))


def main(out, folders):
    sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
    from atparser import to_markdown
    from atparser.convert import convert
    warnings.simplefilter("ignore")
    for i, path in enumerate(samples(folders)):
        for run in (lambda: to_markdown(path), lambda: convert(path, out, log=None)) if i % 4 == 0 else (lambda: to_markdown(path),):
            try:
                run()
            except Exception:  # noqa: BLE001  (a damaged sample still trains the error paths)
                pass


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])

<h1 align="center">The most accurate parser for 20 file formats,<br>and the fastest in 14</h1>

<p align="center"><b>AtParser</b> turns Word, Excel, PowerPoint, PDF, HWP, mail and web pages into clean Markdown, built for RAG.<br>
One function, no GPU, <b>2.2 ms</b> per file on average.</p>

<p align="center"><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="#quick-start">Quick start</a> · <a href="#built-for-rag">RAG</a> · <a href="#atparser--atocr">With AtOCR</a> · <a href="#benchmarks">Benchmarks</a> · <a href="#evaluation-data">Evaluation data</a> · <a href="#licence">Licence</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-en-dark.png">
  <img src="assets/hero-en.png" width="100%" alt="Accuracy against speed. AtParser is at the top right with 97.4 points, 463 documents per second and all 20 formats">
</picture>

<sub>Structure scores and speed without OCR, our own measurements, December 2026. Accuracy: highest mean score, first or joint first in all 20 formats. Speed: one CPU core, compared with the parsers that read two or more formats. On average AtParser is the fastest of those with three or more. unhwp, the one faster parser in the chart, extracts simply and drops complex structure such as merged cells and tables inside tables. AtParser keeps the structure and order of the document. [All numbers](#benchmarks)</sub>

> **Scans and pictures too?** Pair it with **[AtOCR](https://github.com/atdev-company/AtOCR)**, our open 0.85B OCR model (Apache 2.0). AtParser reads what the file contains, AtOCR reads what is only visible, and AtParser joins both into one Markdown document. [How to combine them](#atparser--atocr)

<table>
<tr>
<td width="25%" valign="top"><b>Most accurate</b><br><br><b>97.4</b> on average over 20 formats, first or joint first in every one. On real files <b>81.7</b>, first in 19 of 20</td>
<td width="25%" valign="top"><b>Tables stay tables</b><br><br>Merged cells and multi-row headers survive. XLSX <b>99.9</b>, next best 87.0. ODS <b>99.9</b>, next best 85.4</td>
<td width="25%" valign="top"><b>Reads Korean HWP files</b><br><br>HWP <b>98.6</b> and HWPX <b>99.1</b>, without Hancom Office. On real government files <b>83</b>, next best 52</td>
<td width="25%" valign="top"><b>Fastest where it counts</b><br><br><b>Fastest in 14 of 20</b> formats among multi-format parsers, second in the other 6. Excel <b>1.9 ms</b>, Word 2.8 ms, PDF 4.0 ms of CPU time</td>
</tr>
<tr>
<td width="25%" valign="top"><b>Made for RAG</b><br><br>In a strict search test the right passage comes first <b>81.6%</b> of the time, on average over 19 formats. The best other parser of each format averages 75.5%</td>
<td width="25%" valign="top"><b>No GPU needed</b><br><br>Runs on a plain CPU. A Rust core does the heavy work, Python stays the interface</td>
<td width="25%" valign="top"><b>Grows with OCR</b><br><br>Add <a href="https://github.com/atdev-company/AtOCR">AtOCR</a> and PDF structure goes from 64.6 to <b>89.0</b>, scans included</td>
<td width="25%" valign="top"><b>Free for noncommercial use</b><br><br>Source is open to read, change and share. <a href="COMMERCIAL.md">Commercial use needs a paid licence</a></td>
</tr>
</table>

## Supported formats

| Kind | Formats |
|---|---|
| Documents | PDF, DOC, DOCX, HWP, HWPX, RTF, ODT |
| Presentations | PPT, PPTX, ODP |
| Spreadsheets | XLS, XLSX, ODS, CSV |
| Mail, web, books | EML, MSG, HTML, EPUB |
| Text | Markdown, TXT |

## What you get

A Word file with a two-row table header and a nested list becomes:

```html
# Service Report

Prepared by the Example Team.

## Usage by region

<table>
<tr><td rowspan="2">Region</td><td colspan="2">Users</td><td rowspan="2">Growth</td></tr>
<tr><td>2025</td><td>2026</td></tr>
<tr><td>North</td><td>1,200</td><td>1,500</td><td>25%</td></tr>
<tr><td>South</td><td>900</td><td>990</td><td>10%</td></tr>
</table>

## Next steps

- Open the new site
  - Hire two engineers
```

The real output also holds short `<!-- document: ... -->` marks under the section headings. They name the document, so that a chunk cut out for search still says where it comes from. Turn them off with `--context-marks off`. In a table with cells that span rows, each covered row starts with a comment that repeats the label of its group, so that the row still makes sense on its own; the table itself is unchanged.

## Built for RAG

| Problem in RAG | What AtParser does |
|---|---|
| A chunk does not say which document it is from | A short mark under every heading names the document, its issuer and date |
| Numbers lose their row and column | Tables keep `rowspan`, `colspan` and multi-row headers, so a cell can be found with its labels |
| Every format needs its own cleaning code | All 20 formats come out in the same Markdown: one chunker, one pipeline |
| Section titles are only bold text | The heading tree is rebuilt from styles, numbering and layout, not from font size alone |
| Filters and citations need facts about the file | JSON with title, authors, dates, language, page count, outline, page headers and footers |
| Citations need a page | `--page-md` also writes Markdown with page marks |
| Tokens cost money | Tables without merged cells become short pipe tables |

<details>
<summary><b>Metadata example</b></summary>

```json
{
  "title": "2025 Annual Report", "authors": ["Kim Minsu"], "language": "ko-KR",
  "created": "2025-03-02T09:15:00Z", "modified": "2025-03-10T18:40:00Z", "page_count": 24,
  "structure": {"n_headings": 37, "heading_levels": {"1": 6, "2": 31}, "outline": ["Overview", "Results", "Outlook"],
                "n_tables": 12, "n_images": 9, "n_formulas": 0, "has_toc": true},
  "page_header": ["2025 Annual Report"], "page_footer": ["ACME Corp."]
}
```

Only values that the file really states are filled in. Nothing is guessed.

</details>

## Quick start

One line, no compiler. The package for 64-bit Linux (x86-64; Ubuntu 22.04, Debian 12, RHEL 9 or newer) and Python 3.12 holds the fast Rust core, already built:

```sh
pip install https://github.com/atdev-company/AtParser/releases/download/v0.1.0/atparser-0.1.0-cp312-cp312-manylinux_2_34_x86_64.whl
```

```sh
atparser report.docx out/
```

```python
from atparser import to_markdown

print(to_markdown("report.docx"))
```

The command writes a Markdown file and a JSON file into `out/`. More options: `atparser --help`. For English mail headers set `ATPARSER_MAIL_LABELS=auto`; the default labels are Korean. To run the tests: `pip install openpyxl python-pptx && python -m unittest discover -s tests` (about 4 minutes).

<details>
<summary><b>Build it yourself</b></summary>

Linux, Python 3.12 and Rust 1.82 or newer ([rustup.rs](https://rustup.rs)). `tools/build.sh` takes about 10 to 15 minutes and prints many harmless warnings. Without Rust, skip the two build lines: the result is the same, only slower.

```sh
git clone https://github.com/atdev-company/AtParser && cd AtParser
python -m venv .venv && . .venv/bin/activate
rustup toolchain install 1.100.1 --profile minimal   # the compiler the speed profile was made with
tools/build.sh
pip install .
```

The build is optimised with the execution profile in `native_rs/` (PGO), which makes it noticeably faster. The profile holds function names and counts, and it fits only rustc 1.100.1 on x86-64 Linux; with another compiler `tools/build.sh` says so and builds without it, with the same results. `ATPARSER_PGO=0` turns it off.

</details>

Windows and macOS are not supported yet. On Windows, use WSL.

## AtParser + AtOCR

A parser reads the text stored in a file. It cannot read a scan, a chart or a photographed table. An OCR model can, but it only sees pixels and has to guess what the file already knows. Together they cover both.

```mermaid
flowchart LR
    D[Document] --> P[AtParser<br>stored text, tables, headings]
    D --> O[AtOCR<br>scans, charts, pictures]
    P --> M[Merge]
    O --> M
    M --> R[One Markdown document]
```

| Mode | What happens | Use it for |
|---|---|---|
| `parser` (default) | AtParser only, no GPU | Digital documents, large volumes |
| `image` | AtOCR reads the pictures inside the document | Reports with charts, tables or screenshots as pictures |
| `page_hybrid` | AtOCR reads whole pages, AtParser checks and merges | Scans, complex layouts, best quality |

What AtOCR adds, parser only → `page_hybrid`:

| Format | Structure score | Text found inside pictures | Right passage as first search hit |
|---|---:|---:|---:|
| PDF | 64.6 → **89.0** | 0% → **92%** | 23% → **44%** |
| HWP | 89.6 → **96.8** | 0% → **92%** | 29% → **49%** |
| DOCX | 88.6 → **95.6** | 4% → **92%** | 32% → **51%** |
| PPTX | 91.2 → **96.4** | 2% → **91%** | 40% → **58%** |

<sub>Documents with pictures, made by us, December 2026. The answers here include the text inside pictures, so the scores differ from the parser table below.</sub>

```sh
pip install vllm==0.27.1 transformers==5.19.0 rapidfuzz
hf download atdev-company/AtOCR --local-dir atocr-model
atparser report.pdf out/ --mode page_hybrid --model atocr-model
```

```python
from atparser import to_markdown

print(to_markdown("report.pdf", mode="page_hybrid", model="atocr-model"))
```

You need an NVIDIA GPU, about 8 GB of disk for the packages and 1.7 GB for the model. The first run took 3 to 7 minutes in our tests, because vLLM prepares the model, and later runs about 1.5 minutes. Most of that is loading the model, so convert many files in one Python process. `ATPARSER_MOPD_GPU_MEM` sets the share of GPU memory (default 0.12). The parser brings its own small runner (`src/atocr`, under AtParser's licence), so download only the model weights and do **not** install the `atocr` package into the same environment. If vLLM lives in another environment, point `ATPARSER_MOPD_PYTHON` to its Python. AtOCR is on [GitHub](https://github.com/atdev-company/AtOCR) and [Hugging Face](https://huggingface.co/atdev-company/AtOCR).

## Benchmarks

### Parsers compared

O: the parser read our test files of that format. Accuracy is the mean structure score and speed the mean number of documents per second on one CPU core, both over the formats that parser reads. No OCR in any parser.

| Parser | Formats | Mean accuracy | Docs per second | PDF | DOCX | DOC | HWP | HWPX | ODT | RTF | PPTX | PPT | ODP | XLSX | XLS | ODS | CSV | HTML | EPUB | EML | MSG | MD | TXT |
|---|---:|---:|---:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| **AtParser** | **20** | **97.4** | 463 | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O |
| Tika | **20** | 56.6 | 0.4 | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O |
| Extractous | **20** | 55.2 | 43 | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O |
| Docling | 18 | 78.6 | 12 | O | O | O | X | X | O | O | O | O | O | O | O | O | O | O | O | O | O | O | O |
| Kreuzberg | 17 | 64.9 | 303 | O | O | O | X | X | O | O | O | O | X | O | O | O | O | O | O | O | O | O | O |
| LibreOffice | 16 | 73.4 | 1.1 | X | O | O | O | O | O | O | O | O | O | O | O | O | O | O | X | X | X | O | O |
| Unstructured | 16 | 63.6 | 18 | O | O | O | X | X | O | O | O | O | X | O | O | X | O | O | O | O | O | O | O |
| MinerU | 14 | 88.7 | – | O | O | O | X | X | O | O | O | O | O | O | O | O | O | O | O | X | X | X | X |
| officeparser | 12 | 61.8 | 4.1 | O | O | X | X | X | O | O | O | X | O | O | X | O | O | O | O | X | X | O | X |
| MarkItDown | 11 | 77.7 | 49 | O | O | X | X | X | X | X | O | X | X | O | O | X | O | O | O | X | O | O | O |
| Pandoc | 10 | 89.4 | 38 | X | O | X | X | X | O | O | O | X | X | O | X | X | O | O | O | X | X | O | O |
| kordoc | 9 | 82.4 | 1.9 | O | O | X | O | O | O | X | O | O | X | O | O | X | X | X | X | X | X | X | X |
| calamine | 3 | 80.8 | 294 | X | X | X | X | X | X | X | X | X | X | O | O | O | X | X | X | X | X | X | X |
| odfpy | 3 | 28.4 | 30 | X | X | X | X | X | O | X | X | X | O | X | X | O | X | X | X | X | X | X | X |
| unhwp | 2 | 79.9 | **838** | X | X | X | O | O | X | X | X | X | X | X | X | X | X | X | X | X | X | X | X |
| rhwp | 2 | 57.6 | 29 | X | X | X | O | O | X | X | X | X | X | X | X | X | X | X | X | X | X | X | X |
| hwp-hwpx-parser | 2 | 56.6 | 197 | X | X | X | O | O | X | X | X | X | X | X | X | X | X | X | X | X | X | X | X |

MinerU reads PDF only through its OCR models, so its accuracy leaves PDF out, and its speed was not measured. Tika was timed on 14 formats. kordoc ran with its built-in OCR off. X also covers tools that only pass the raw file source through, such as MarkItDown with RTF and EML. Docling needs LibreOffice for DOC, RTF, PPT and XLS, and its OpenDocument extra for ODT, ODS and ODP. LibreOffice reads HWP and HWPX with the H2Orestart extension.

### Accuracy and speed, format by format

Structure score: how much of the text, tables, lists and headings survives, 100 is perfect. Speed: CPU milliseconds per document, lower is better. No OCR in any parser.

| Format | Made files: AtParser | Best other | Real files: AtParser | Best other | Speed: AtParser | Fastest other (2+ formats) |
|---|---:|---:|---:|---:|---:|---:|
| DOCX | **98.6** | 97.5 Docling | **79.2** | 58.8 mineru | **2.80** | 4.79 Kreuzberg |
| DOC | **98.7** | 96.6 Docling | **74.9** | 53.9 Docling | 2.00 | **1.79** Kreuzberg |
| HWP | **98.6** | 91.0 unhwp | **83.4** | 63.0 kordoc | 2.30 | **1.45** unhwp |
| HWPX | **99.1** | 94.6 kordoc | **82.8** | 58.1 kordoc | 2.68 | **0.99** unhwp |
| ODT | **99.0** | 97.2 kordoc | 86.4 | **93.1** kordoc | **2.29** | 2.85 Kreuzberg |
| RTF | **99.5** | 97.6 Docling | **72.9** | 49.9 Docling | **4.28** | 12.20 Kreuzberg |
| PDF | **67.5** | 63.8 pymupdf4llm | **70.1** | 67.8 Docling | **3.96** | 7.65 Kreuzberg |
| PPTX | **97.4** | 89.0 Docling | **73.8** | 61.2 mineru | **1.88** | 2.32 Kreuzberg |
| PPT | **98.1** | 88.4 Docling | **65.4** | 63.0 mineru | **1.47** | 1.80 Kreuzberg |
| ODP | **98.1** | 88.9 Docling | **84.0** | 77.8 Docling | **5.47** | 43.32 Extractous |
| XLSX | **99.9** | 87.0 MinerU | **86.8** | 60.4 kordoc | **1.92** | 2.35 Kreuzberg |
| XLS | **96.7** | 89.1 MinerU | **84.3** | 59.7 Kreuzberg | 2.36 | **1.96** Kreuzberg |
| ODS | **99.9** | 85.4 MinerU | **90.5** | 65.6 Kreuzberg | 2.78 | **2.10** Kreuzberg |
| CSV | **100.0** | **100.0** Unstructured | **96.2** | 75.5 Kreuzberg | **0.50** | 1.39 Kreuzberg |
| HTML | **99.9** | 94.8 Pandoc | **77.6** | 63.0 Docling | **9.70** | 12.34 Docling |
| EPUB | **99.7** | 94.9 Pandoc | **82.1** | 59.4 mineru | 1.29 | **0.87** Kreuzberg |
| EML | **100.0** | 94.1 Extractous | **91.2** | 77.9 Docling | **1.97** | 10.00 Docling |
| MSG | **98.2** | 59.3 Tika | **80.5** | 74.4 Tika | **4.80** | 8.17 MarkItDown |
| Markdown | **100.0** | **100.0** MarkItDown | **93.2** | 91.7 MarkItDown | **1.43** | 1.62 Kreuzberg |
| TXT | **100.0** | **100.0** MarkItDown | **78.6** | 63.4 Docling | **0.72** | 1.45 Kreuzberg |
| **Mean** | **97.4** | | **81.7** | 66.9 | **2.2** | |

- **Made files:** 1,679 documents from our own generators, so the answers are exact. One third of the PDF files are scans, which no parser can read without OCR.
- **Real files:** 1,334 files from the web and public data portals. The scoring is stricter (seven standard measures), so all scores are lower.
- **Speed:** public build with the shipped profile, one CPU core. Format by format: geometric mean over 60 documents (30 for CSV and TXT) for AtParser and the parsers closest to it, ten documents for the slower ones. Mean over formats, chart and comparison table: the same ten documents for every parser, median per format. Timed on 31 December 2026, start-up not counted, except for tools that start anew for every file: Tika, LibreOffice, officeparser and kordoc. The mean is the geometric mean.
- **Tools for one format** that are faster than AtParser but keep less structure: pypdfium2 for PDF (4.4 ms) and inscriptis for HTML (2.3 ms).
- **XLS** files with drawings need LibreOffice. With it the score rises from 96.7 to 99.7.

### Head to head

Only the formats that both parsers read. Real files for accuracy.

| Parser | Shared formats | AtParser, real files | Other parser | AtParser, ms | Other parser, ms |
|---|---:|---:|---:|---:|---:|
| Kreuzberg | 17 | **81.4** | 52.7 | **2.0** | 3.3 |
| Extractous | 20 | **81.7** | 44.0 | **2.1** | 23.0 |
| Tika | 20 | **81.7** | 45.4 | **2.2** | 2,707.3 |
| Unstructured | 16 | **80.8** | 45.4 | **2.0** | 54.3 |
| LibreOffice | 16 | **81.9** | 53.9 | **2.0** | 947.3 |
| MarkItDown | 11 | **82.0** | 55.9 | **1.9** | 20.3 |
| Pandoc | 10 | **82.7** | 61.3 | **1.7** | 26.4 |
| Docling | 18 | **81.5** | 60.6 | **2.1** | 86.8 |
| MinerU | 13 | **81.1** | 58.0 | – | – |

### Search

Share of questions whose right passage is found, when its heading, table row and list level must also be right. 5,532 questions, the same embedding model (BGE-M3) for all.

| Format | First hit: AtParser | Best other | Top five: AtParser | Best other |
|---|---:|---:|---:|---:|
| CSV | **98.6** | **98.6** officeparser | **100.0** | **100.0** |
| DOC | **78.4** | 76.0 Docling | **99.2** | 97.6 |
| DOCX | **81.2** | **81.2** Docling | **99.2** | 98.8 |
| EML | **81.6** | 75.2 Extractous | **98.4** | 97.2 |
| EPUB | **80.3** | 77.9 Extractous | 95.2 | **95.6** |
| HTML | **77.6** | 76.0 MinerU | **98.8** | **98.8** |
| HWP | **78.3** | 77.5 unhwp | **98.3** | 96.6 |
| HWPX | **78.0** | 77.2 kordoc | **97.6** | 96.0 |
| Markdown | 81.4 | **81.5** Pandoc | 98.0 | **98.3** |
| MSG | **78.8** | 56.0 Tika | **96.4** | 76.4 |
| ODP | **84.4** | 80.8 Docling | **99.2** | 96.0 |
| ODS | **88.4** | 61.8 MinerU | **96.4** | 73.5 |
| ODT | 79.1 | **80.2** Docling | **99.5** | 99.2 |
| PDF | **44.8** | 41.6 opendataloader-pdf | **58.0** | 56.8 |
| PPT | **88.0** | 67.2 Docling | **97.6** | 79.6 |
| PPTX | **85.6** | 70.8 MinerU | **97.6** | 88.4 |
| RTF | 83.7 | **85.6** Docling | 97.7 | **98.2** |
| XLS | **92.2** | 84.0 Extractous | **99.6** | 94.7 |
| XLSX | **89.5** | 85.4 Tika | **98.0** | **98.0** |

At the first hit AtParser is first or level in 16 of 19 formats and at most 1.9 points behind in the others. Without the document marks it is first or level in 11. On 31 December we corrected the answer key and scored every parser again: 340 answers repaired, mostly title questions, and 14 of 4,650 questions dropped because two answers fit. After that the four formats where AtParser was second (HWP, ODT, RTF, Markdown) got 896 more questions, mostly about tables, to see whether the gap was real; the other 15 formats were not tested again. For these four the table shows old and new questions together, weighted to the same mix of question types as the other formats, and a format counts as first only if the plain mean agrees. HWP moved to first. The gaps in all four, HWP included, are within chance. The tie on CSV depends on 3 of the dropped questions. LibreOffice was installed for this test, because Docling needs it for four formats. AtParser uses it only for XLS files with drawings, and without it XLS is at 84.0.

### With OCR: three modes, every format

Documents with pictures. The answers include the text inside the pictures. `P` is `parser`, `I` is `image`, `H` is `page_hybrid`.

| Format | Structure P | I | H | Picture text P | I | H | First hit P | I | H |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| DOCX | 88.6 | 95.6 | 95.6 | 4.2 | 87.9 | 92.1 | 31.9 | 49.2 | 50.6 |
| DOC | 92.0 | 97.0 | 97.0 | 0.0 | 89.4 | 92.2 | 31.3 | 48.1 | 50.3 |
| HWP | 89.6 | 96.7 | 96.8 | 0.0 | 88.5 | 91.8 | 29.4 | 46.5 | 48.7 |
| HWPX | 91.7 | 96.7 | 96.8 | 0.0 | 87.9 | 91.9 | 29.1 | 46.9 | 46.1 |
| ODT | 90.4 | 95.9 | 95.9 | 2.0 | 89.7 | 92.7 | 32.2 | 44.1 | 48.6 |
| RTF | 91.2 | 96.7 | 97.0 | 0.0 | 87.0 | 90.7 | 31.1 | 49.5 | 50.1 |
| PDF | 64.6 | 88.9 | 89.0 | 0.0 | 86.6 | 91.7 | 23.4 | 42.3 | 43.5 |
| IMG | – | 85.9 | 85.9 | – | 77.3 | 77.3 | – | 57.3 | 57.3 |
| PPTX | 91.2 | 96.4 | 96.4 | 2.5 | 87.0 | 91.2 | 40.2 | 56.4 | 58.3 |
| PPT | 92.2 | 97.2 | 97.2 | 0.1 | 87.4 | 90.0 | 42.7 | 64.1 | 67.4 |
| ODP | 93.2 | 97.0 | 97.0 | 2.7 | 88.0 | 90.3 | 44.7 | 60.6 | 61.5 |
| XLSX | 95.8 | 98.8 | 98.8 | 0.9 | 86.8 | 91.1 | 38.8 | 51.3 | 50.6 |
| XLS | 94.2 | 98.7 | 98.7 | 0.6 | 87.7 | 91.4 | 40.9 | 53.7 | 52.4 |
| ODS | 95.3 | 98.5 | 98.5 | 1.6 | 88.0 | 92.0 | 44.7 | 53.2 | 51.8 |
| HTML | 90.0 | 96.5 | 96.5 | 0.0 | 87.0 | 91.5 | 33.5 | 46.6 | 49.1 |
| EPUB | 91.1 | 97.3 | 97.3 | 0.0 | 88.4 | 92.3 | 36.9 | 55.1 | 53.1 |
| EML | 92.1 | 97.5 | 97.5 | 0.2 | 89.7 | 93.1 | 32.5 | 44.8 | 46.7 |
| MSG | 91.9 | 95.9 | 95.9 | 0.1 | 88.4 | 91.8 | 39.0 | 53.1 | 53.5 |
| Markdown | 89.9 | 96.4 | 96.5 | 0.0 | 87.6 | 92.8 | 33.0 | 50.4 | 50.6 |
| CSV | 100.0 | 100.0 | 100.0 | – | – | – | 96.7 | 96.7 | 96.7 |
| TXT | 100.0 | 100.0 | 100.0 | – | – | – | 90.8 | 90.8 | 90.8 |

### Which OCR model works best inside AtParser?

The same parser and merge, only the OCR model changes. 4,800 documents and 68,288 questions.

| OCR model | Structure score | Right passage first | In the top five |
|---|---:|---:|---:|
| **AtOCR** (0.85B) | **98.7** | **57.9** | **89.0** |
| OvisOCR3 (0.85B) | 97.6 | 56.3 | 87.4 |
| PaddleOCR-VL (0.9B) | 97.3 | 56.0 | 86.6 |
| MinerU2.5 (1.2B) | 96.8 | 55.5 | 85.9 |

### Korean HWP files from real life

Press releases of the Korean government, collected later as a separate test.

| AtParser | kordoc | hwp-hwpx-parser | unhwp | LibreOffice | pyhwp | Tika |
|---:|---:|---:|---:|---:|---:|---:|
| **83.4** | 52.4 | 45.7 | 45.4 | 44.1 | 43.4 | 36.5 |

## Evaluation data

| Test | Documents | Questions | What is inside | Answers |
|---|---:|---:|---|---|
| Structure, made files | 1,679 | – | 20 formats, up to 90 each: reports, forms, notices, slides, sheets, mail in Korean, English, Chinese and Japanese | Exact, written by the generator |
| Structure, real files | 1,334 | – | 20 formats, about 67 each, Korean and English: statistics, forms, manuals, papers, notices, laws, slides, mail | Written by an AI model, checked against the files, frozen |
| Search | 1,649 | 5,532 | 19 formats: section, table, list and heading questions | Exact |
| Three modes | 1,769 | 9,411 | The same kinds with charts, tables, screenshots and scans as pictures | Exact |
| OCR models | 4,800 | 68,288 | Two separately made sets with pictures | Exact |
| New real files | 140 | – | HWP and MSG collected later | Written by an AI model in two passes |

- **Where the real files come from:** Common Crawl, public data portals (Korea, United Kingdom, Ireland, Canada, Australia), Zenodo, test files of open-source tools, public mail collections, public-domain books.
- **Fairness:** test answers were never used to tune the parser. Every parser got the same files and the same clean-up of its output, and is scored only on the formats it reads. A crash or an empty output counts as zero. Exceptions on the real files: one workbook (for five parsers) and two books (for one) were left out because their output took too long to score.
- **Limits:** we built these tests ourselves and the made files follow our own idea of a good document, so try your own files too. MinerU has no speed figure because we did not time it.
- **Not published:** the real files belong to their authors and some contain personal data, so we publish the results and not the files.

## Programs that are not included

| Program | Needed for |
|---|---|
| LibreOffice | HWP 3.x, XLS files with drawings, `page_hybrid` with Office files. If it is not on `PATH`, set `ATPARSER_SOFFICE=/path/to/soffice`. Without it, AtParser draws the pages itself, which is less exact |
| Poppler | `image` and `page_hybrid` with PDF |
| Chromium | `page_hybrid` with HTML and mail |

## Licence

AtParser is **source-available** under the [PolyForm Noncommercial License 1.0.0](LICENSE). You can read, change and share the code for any noncommercial purpose.

| Who and what | Cost |
|---|---|
| Personal projects, study and hobby without commercial aim | Free |
| Schools, public research, charities, government institutions | Free |
| Use for a commercial purpose, such as the business of a company | [Paid licence](COMMERCIAL.md) |
| Part of a paid product or service | [Paid licence](COMMERCIAL.md) |

The [AtOCR](https://github.com/atdev-company/AtOCR) model is separate and free for everyone, business included (Apache 2.0). Only the parser needs a commercial licence.

**Commercial licence, trials and questions: atdev@atdev.co.kr**

This table is a summary, the [licence text](LICENSE) decides. Third-party material keeps its own licences: [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES).

“본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”

Copyright (c) 2026 주식회사 앳데브 (ATDEV), Republic of Korea · https://www.atdev.co.kr

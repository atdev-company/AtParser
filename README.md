<h1 align="center">AtParser</h1>

<p align="center"><b>20 document formats to clean Markdown, built for RAG.</b><br>
Word, Excel, PowerPoint, PDF, HWP, mail and web pages. One function, no GPU, milliseconds per file.</p>

<p align="center"><b>English</b> · <a href="README.ko.md">한국어</a> · <a href="#quick-start">Quick start</a> · <a href="#atparser--atocr">With AtOCR</a> · <a href="#benchmarks">Benchmarks</a> · <a href="#licence">Licence</a></p>

> **Scans and pictures too?** Pair it with **[AtOCR](https://github.com/atdev-company/AtOCR)**, our open 0.85B OCR model (Apache 2.0). AtParser reads what the file contains, AtOCR reads what is only visible, and AtParser joins both into one Markdown document. [How to combine them](#atparser--atocr)

<table>
<tr>
<td width="25%" valign="top"><b>1. Best structure in our test</b><br><br><b>1st in 17 of 20</b> formats and level in 2 more, against 20+ open-source parsers</td>
<td width="25%" valign="top"><b>2. Tables stay tables</b><br><br>Merged cells and multi-row headers survive. XLSX <b>99.9</b>, next best 87.0. PPT <b>98.1</b>, next best 74.1</td>
<td width="25%" valign="top"><b>3. Reads Korean HWP files</b><br><br>HWP <b>98.6</b> and HWPX <b>99.1</b>, without Hancom Office. On real government files <b>83</b>, next best 52</td>
<td width="25%" valign="top"><b>4. Fast</b><br><br><b>Fastest in 15 of 20</b> formats. An Excel file takes <b>1.8 ms</b>, a Word file 3 ms of CPU time</td>
</tr>
<tr>
<td width="25%" valign="top"><b>5. Made for RAG</b><br><br>First or level in <b>17 of 19</b> formats when the search hit must have the right heading, table row and list</td>
<td width="25%" valign="top"><b>6. No GPU needed</b><br><br>Runs on a plain CPU. A Rust core does the heavy work, Python stays the interface</td>
<td width="25%" valign="top"><b>7. Grows with OCR</b><br><br>Add <a href="https://github.com/atdev-company/AtOCR">AtOCR</a> and PDF structure goes from 64.6 to <b>89.0</b>, scans included</td>
<td width="25%" valign="top"><b>8. Free for noncommercial use</b><br><br>Source is open to read, change and share. <a href="COMMERCIAL.md">Commercial use needs a paid licence</a></td>
</tr>
</table>

<sub>All numbers are our own measurements, December 2026, mostly on documents we made ourselves. Details and the formats where others are ahead: [Benchmarks](#benchmarks).</sub>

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

The real output also holds short `<!-- document: ... -->` marks under the section headings. They name the document, so that a chunk cut out for search still says where it comes from. Turn them off with `--context-marks off`.

## Quick start

Python 3.12 and a Rust toolchain on Linux.

```sh
git clone https://github.com/atdev-company/AtParser && cd AtParser
python -m venv .venv && . .venv/bin/activate
tools/build.sh
pip install .
```

```sh
atparser report.docx out/
```

```python
from atparser import to_markdown

print(to_markdown("report.docx"))
```

The command writes a Markdown file and a JSON file into `out/`. More options: `atparser --help`. If the two Rust modules are not built, AtParser runs in pure Python, slower.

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

You need an NVIDIA GPU for a comfortable speed. The first start takes two to three minutes, because vLLM prepares the model. The parser brings its own small runner (`src/atocr`, under AtParser's licence), so download only the model weights and do **not** install the `atocr` package into the same environment. If vLLM lives in another environment, point `ATPARSER_MOPD_PYTHON` to its Python. AtOCR is on [GitHub](https://github.com/atdev-company/AtOCR) and [Hugging Face](https://huggingface.co/atdev-company/AtOCR).

## Benchmarks

### Structure

How much of the text, tables, lists and headings survives. 100 is perfect. No OCR is used.

| Format | AtParser | Best other parser | |
|---|---:|---:|---|
| HWP | **98.6** | 91.0 | unhwp |
| HWPX | **99.1** | 94.6 | kordoc |
| DOCX | **98.6** | 97.5 | docling |
| DOC | **98.7** | 96.0 | LibreOffice |
| ODT | **99.0** | 97.2 | kordoc |
| RTF | **99.5** | 95.9 | LibreOffice |
| PDF | **67.9** | 63.8 | pymupdf4llm |
| HTML | **99.9** | 94.8 | pandoc |
| EPUB | **99.7** | 94.9 | pandoc |
| EML | **100.0** | 94.1 | extractous |
| MSG | **98.2** | 59.3 | Tika |
| XLSX | **99.9** | 87.0 | mineru |
| XLS | **99.7** | 89.1 | mineru |
| ODS | **99.9** | 85.4 | mineru |
| PPTX | **97.4** | 89.0 | docling |
| PPT | **98.1** | 74.1 | LibreOffice |
| ODP | **98.1** | 77.8 | LibreOffice |
| Markdown | 99.9 | **100.0** | markitdown |
| CSV | **100.0** | **100.0** | pandoc |
| TXT | **100.0** | **100.0** | pandoc |

<sub>We made the test documents and their answers ourselves, so try your own files too. One third of the PDF files are scans, which no parser can read without OCR. The figure for real HWP files (83 against 52) comes from Korean government press releases whose answers were transcribed by an AI model.</sub>

### Speed

CPU milliseconds per document, returning Markdown or text. Lower is better.

| Format | AtParser | Fastest other parser | |
|---|---:|---:|---|
| HWP | 2.8 | **1.4** | unhwp |
| HWPX | 3.3 | **1.0** | unhwp |
| DOCX | **3.0** | 14.7 | docx2python |
| DOC | 2.5 | **2.4** | kreuzberg |
| ODT | **2.6** | 22.3 | odfpy |
| RTF | **3.1** | 9.6 | kreuzberg |
| PDF | 6.4 | **4.4** | pypdfium2 |
| HTML | 3.1 | **2.3** | inscriptis |
| EPUB | **2.0** | 11.9 | markitdown |
| EML | **2.3** | 5.4 | mail-parser |
| MSG | **2.3** | 8.0 | extract-msg |
| XLSX | **1.8** | 3.3 | calamine |
| XLS | **2.5** | 4.3 | calamine |
| ODS | **2.0** | 2.8 | calamine |
| PPTX | **2.3** | 3.1 | kreuzberg |
| PPT | **1.8** | 2.9 | kreuzberg |
| ODP | **6.0** | 68.7 | extractous |
| Markdown | **1.2** | 2.3 | kreuzberg |
| CSV | **0.6** | 1.9 | kreuzberg |
| TXT | **0.9** | 1.8 | kreuzberg |

<sub>30 December 2026, median of ten documents per format, one CPU core, start-up time not counted. In HWP, HWPX, PDF and HTML a lighter parser is faster, but AtParser keeps more of the structure.</sub>

### Search

How often the right passage is the first hit, when its heading, table row and list level must also be right. AtParser is first or level in 17 of 19 formats and slightly behind in Markdown and CSV. Without the document marks it is first in 14 of 19.

## Programs that are not included

| Program | Needed for |
|---|---|
| LibreOffice | HWP 3.x, some old Office files, `page_hybrid` |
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

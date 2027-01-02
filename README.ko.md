<h1 align="center">20개 파일 포맷에서 가장 정확한 파서,<br>14개 포맷에서는 가장 빠른 파서</h1>

<p align="center"><b>AtParser</b>는 워드, 엑셀, 파워포인트, PDF, 한글, 메일, 웹 문서를 깔끔한 마크다운으로 바꿉니다. RAG를 위해 만들었습니다.<br>
함수 하나로, GPU 없이, 파일 하나에 평균 <b>2.2ms</b>.</p>

<p align="center"><a href="README.md">English</a> · <b>한국어</b> · <a href="#빠른-시작">빠른 시작</a> · <a href="#rag에-맞춘-기능">RAG</a> · <a href="#atparser--atocr">AtOCR과 함께 쓰기</a> · <a href="#벤치마크">벤치마크</a> · <a href="#평가-데이터">평가 데이터</a> · <a href="#라이선스">라이선스</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/hero-ko-dark.png">
  <img src="assets/hero-ko.png" width="100%" alt="정확도와 속도 비교. AtParser가 97.4점, 초당 463개, 20개 포맷으로 오른쪽 위에 있습니다">
</picture>

<sub>OCR 없이 저희가 직접 측정한 값입니다(2026년 12월). 정확도는 평균 점수가 가장 높고, 20개 포맷 전부에서 1위입니다(공동 3개 포함). 속도는 CPU 코어 하나로 측정했고, 포맷을 2개 이상 읽는 파서끼리 비교했습니다. 3개 이상 읽는 파서 중에서는 평균도 가장 빠릅니다. 그래프에서 AtParser보다 빠른 unhwp는 병합된 칸, 표 속의 표 같은 복잡한 구조를 살리지 않고 단순하게 추출하는 파서입니다. AtParser는 문서의 구조와 순서를 유지하며 추출합니다. [전체 수치](#벤치마크)</sub>

> **스캔본과 그림도 읽어야 하나요?** 저희가 공개한 0.85B OCR 모델 **[AtOCR](https://github.com/atdev-company/AtOCR)**(Apache 2.0)과 함께 쓰세요. 파일에 저장된 내용은 AtParser가, 눈에만 보이는 내용은 AtOCR이 읽고, AtParser가 둘을 마크다운 하나로 합칩니다. [함께 쓰는 방법](#atparser--atocr)

<table>
<tr>
<td width="25%" valign="top"><b>가장 정확합니다</b><br><br>20개 포맷 평균 <b>97.4점</b>. 20개 전부 1위(공동 포함). 실제 문서에서도 <b>81.7점</b>, 20개 중 19개 1위</td>
<td width="25%" valign="top"><b>표가 표로 남습니다</b><br><br>병합된 칸과 여러 줄 머리글까지 유지합니다. XLSX <b>99.9</b>(다음 87.0), ODS <b>99.9</b>(다음 85.4)</td>
<td width="25%" valign="top"><b>한글 파일에 강합니다</b><br><br>한컴오피스 없이 HWP <b>98.6</b>, HWPX <b>99.1</b>. 실제 정부 문서에서도 <b>83</b>점으로 다음 파서는 52점</td>
<td width="25%" valign="top"><b>빠릅니다</b><br><br>여러 포맷을 읽는 파서 중 <b>20개 포맷 중 14개 1위, 6개 2위</b>. 엑셀 <b>1.9ms</b>, 워드 2.8ms, PDF 4.0ms(CPU 시간)</td>
</tr>
<tr>
<td width="25%" valign="top"><b>RAG를 위해 만들었습니다</b><br><br>제목, 표의 행, 목록까지 맞아야 하는 검색 시험에서 첫 결과가 정답인 비율 <b>81.6%</b>. 포맷마다 가장 좋은 다른 파서의 평균은 75.5%</td>
<td width="25%" valign="top"><b>GPU가 필요 없습니다</b><br><br>일반 CPU에서 돌아갑니다. 무거운 일은 Rust가 하고, 파이썬으로 편하게 씁니다</td>
<td width="25%" valign="top"><b>OCR로 더 강해집니다</b><br><br><a href="https://github.com/atdev-company/AtOCR">AtOCR</a>을 붙이면 스캔본이 섞인 PDF의 구조 점수가 64.6에서 <b>89.0</b>으로 오릅니다</td>
<td width="25%" valign="top"><b>비상업용은 무료</b><br><br>소스를 읽고 고치고 나눌 수 있습니다. <a href="COMMERCIAL.md">상업용은 유료 라이선스</a>가 필요합니다</td>
</tr>
</table>

## 지원 포맷

| 종류 | 포맷 |
|---|---|
| 문서 | PDF, DOC, DOCX, HWP, HWPX, RTF, ODT |
| 발표자료 | PPT, PPTX, ODP |
| 스프레드시트 | XLS, XLSX, ODS, CSV |
| 메일, 웹, 전자책 | EML, MSG, HTML, EPUB |
| 텍스트 | 마크다운, TXT |

## 변환 예시

두 줄짜리 표 머리와 여러 단계 목록이 있는 워드 파일은 이렇게 바뀝니다.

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

실제 결과에는 소제목 아래에 `<!-- document: ... -->` 표시도 들어갑니다. 문서 이름을 적어 두어, 검색용으로 잘라낸 조각도 어느 문서에서 왔는지 알 수 있습니다. `--context-marks off`로 끌 수 있습니다. 여러 줄에 걸쳐 병합된 칸이 있는 표에는 줄마다 어느 항목인지 주석으로 한 번 더 적어, 표가 잘려도 뜻이 통하게 합니다. 표 구조는 그대로입니다.

## RAG에 맞춘 기능

| RAG에서 생기는 문제 | AtParser가 하는 일 |
|---|---|
| 청크만 보면 어느 문서인지 모른다 | 제목마다 문서 이름, 발행처, 날짜를 짧게 적어 둡니다 |
| 숫자가 어느 행, 어느 열인지 모른다 | `rowspan`, `colspan`, 여러 줄 머리글을 유지해 칸과 항목 이름이 함께 검색됩니다 |
| 포맷마다 전처리 코드가 따로 필요하다 | 20개 포맷이 모두 같은 형식으로 나와 청킹도 파이프라인도 하나면 됩니다 |
| 소제목이 그냥 굵은 글씨로 나온다 | 글자 크기뿐 아니라 스타일, 번호, 배치를 보고 제목 단계를 복원합니다 |
| 날짜나 작성자로 거르고 싶다 | 제목, 작성자, 날짜, 언어, 쪽 수, 목차, 머리글, 바닥글을 JSON으로 줍니다 |
| 출처에 쪽 번호가 필요하다 | `--page-md`를 쓰면 쪽 표시가 있는 마크다운도 만듭니다 |
| 토큰 비용이 부담된다 | 병합이 없는 표는 짧은 파이프 표로 씁니다 |

<details>
<summary><b>메타데이터 예시</b></summary>

```json
{
  "title": "2025년 연차보고서", "authors": ["김민수"], "language": "ko-KR",
  "created": "2025-03-02T09:15:00Z", "modified": "2025-03-10T18:40:00Z", "page_count": 24,
  "structure": {"n_headings": 37, "heading_levels": {"1": 6, "2": 31}, "outline": ["개요", "실적", "전망"],
                "n_tables": 12, "n_images": 9, "n_formulas": 0, "has_toc": true},
  "page_header": ["2025년 연차보고서"], "page_footer": ["(주)예시"]
}
```

파일에 실제로 적힌 값만 넣고, 추측해서 채우지 않습니다.

</details>

## 빠른 시작

한 줄이면 설치됩니다. Rust를 깔거나 빌드할 필요가 없습니다. 빠른 Rust 코어가 미리 빌드되어 들어 있습니다. 64비트 리눅스(x86-64, 우분투 22.04·데비안 12·RHEL 9 이상)와 Python 3.12에서 쓸 수 있습니다.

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

명령어를 쓰면 `out/`에 마크다운 파일과 JSON 파일이 만들어집니다. 다른 옵션은 `atparser --help`로 볼 수 있습니다. 메일의 보낸 사람, 받는 사람 표시는 기본이 한국어이고, `ATPARSER_MAIL_LABELS=auto`로 두면 메일 언어를 따릅니다. 테스트는 `pip install openpyxl python-pptx && python -m unittest discover -s tests`로 돌립니다(약 4분).

<details>
<summary><b>직접 빌드하기</b></summary>

리눅스, Python 3.12, Rust 1.82 이상([rustup.rs](https://rustup.rs))이 필요합니다. `tools/build.sh`는 10~15분쯤 걸리고 경고가 많이 나오지만 문제없습니다. Rust가 없으면 빌드 줄 두 개를 건너뛰어도 되고, 결과는 같고 속도만 느려집니다.

```sh
git clone https://github.com/atdev-company/AtParser && cd AtParser
python -m venv .venv && . .venv/bin/activate
rustup toolchain install 1.100.1 --profile minimal   # the compiler the speed profile was made with
tools/build.sh
pip install .
```

빌드는 `native_rs/`에 든 실행 프로파일(PGO)로 최적화되어 눈에 띄게 빨라집니다. 프로파일에는 함수 이름과 실행 횟수만 들어 있고, x86-64 리눅스의 rustc 1.100.1에만 맞습니다. 다른 컴파일러라면 `tools/build.sh`가 알려 주고 프로파일 없이 빌드하며 결과는 같습니다. `ATPARSER_PGO=0`으로 끌 수 있습니다.

</details>

윈도우와 맥은 아직 지원하지 않습니다. 윈도우에서는 WSL로 쓸 수 있습니다.

## AtParser + AtOCR

파서는 파일에 저장된 글자를 읽습니다. 스캔본, 차트, 사진으로 찍힌 표는 읽지 못합니다. OCR은 읽을 수 있지만 화면만 보기 때문에 파일이 이미 알고 있는 것도 추측해야 합니다. 둘을 합치면 서로 빈틈을 채웁니다.

```mermaid
flowchart LR
    D[문서] --> P[AtParser<br>저장된 글자, 표, 제목]
    D --> O[AtOCR<br>스캔, 차트, 그림]
    P --> M[합치기]
    O --> M
    M --> R[마크다운 하나]
```

| 방식 | 하는 일 | 알맞은 경우 |
|---|---|---|
| `parser` (기본) | AtParser만 사용, GPU 필요 없음 | 디지털 문서, 많은 양 |
| `image` | 문서 속 그림만 AtOCR이 읽음 | 차트, 표, 화면이 그림으로 들어간 보고서 |
| `page_hybrid` | 쪽 전체를 AtOCR이 읽고 AtParser가 확인해서 합침 | 스캔본, 복잡한 배치, 최고 품질 |

AtOCR을 붙이면 달라지는 점입니다. (파서만 → `page_hybrid`)

| 포맷 | 구조 점수 | 그림 속 글자를 찾은 비율 | 맞는 대목이 첫 검색 결과로 나온 비율 |
|---|---:|---:|---:|
| PDF | 64.6 → **89.0** | 0% → **92%** | 23% → **44%** |
| HWP | 89.6 → **96.8** | 0% → **92%** | 29% → **49%** |
| DOCX | 88.6 → **95.6** | 4% → **92%** | 32% → **51%** |
| PPTX | 91.2 → **96.4** | 2% → **91%** | 40% → **58%** |

<sub>그림이 든 문서를 직접 만들어 2026년 12월에 측정했습니다. 여기서는 그림 속 글자까지 정답에 들어 있어 아래 파서 비교표와 점수가 다릅니다.</sub>

```sh
pip install vllm==0.27.1 transformers==5.19.0 rapidfuzz
hf download atdev-company/AtOCR --local-dir atocr-model
atparser report.pdf out/ --mode page_hybrid --model atocr-model
```

```python
from atparser import to_markdown

print(to_markdown("report.pdf", mode="page_hybrid", model="atocr-model"))
```

NVIDIA GPU와 디스크 약 10GB(패키지 8GB, 모델 1.7GB)가 필요합니다. 처음 실행할 때는 vLLM이 모델을 준비하느라 3~7분, 그다음부터는 1분 30초쯤 걸렸습니다. 대부분 모델을 불러오는 시간이니, 파일이 많으면 파이썬 프로세스 하나에서 이어서 변환하세요. GPU 메모리 비율은 `ATPARSER_MOPD_GPU_MEM`으로 정합니다(기본 0.12). 실행 코드(`src/atocr`, AtParser 라이선스 적용)는 파서에 들어 있으니 모델 가중치만 내려받으세요. 같은 환경에 `atocr` 패키지를 함께 설치하지 **마세요**. vLLM이 다른 환경에 있으면 `ATPARSER_MOPD_PYTHON`에 그 환경의 파이썬을 지정하면 됩니다. AtOCR은 [GitHub](https://github.com/atdev-company/AtOCR)와 [Hugging Face](https://huggingface.co/atdev-company/AtOCR)에 있습니다.

## 벤치마크

### 파서별 지원 포맷, 정확도, 속도

O는 시험 파일을 실제로 읽어 낸 포맷입니다. 정확도는 평균 구조 점수, 속도는 CPU 코어 하나로 1초에 읽는 문서 수입니다. 둘 다 그 파서가 읽는 포맷만 평균했고, OCR은 쓰지 않았습니다.

| 파서 | 포맷 수 | 평균 정확도 | 초당 문서 수 | PDF | DOCX | DOC | HWP | HWPX | ODT | RTF | PPTX | PPT | ODP | XLSX | XLS | ODS | CSV | HTML | EPUB | EML | MSG | MD | TXT |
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

MinerU는 PDF를 OCR로만 읽어서 정확도 평균에서 PDF를 뺐고, 속도는 측정하지 않았습니다. Tika의 속도는 14개 포맷으로 측정했고, kordoc은 자체 OCR을 끄고 돌렸습니다. 파일 원문을 그대로 내보내기만 하는 경우는 X로 표시했습니다(예: MarkItDown의 RTF, EML). Docling은 DOC, RTF, PPT, XLS를 읽을 때 LibreOffice가, ODT, ODS, ODP를 읽을 때 추가 패키지가 필요합니다. LibreOffice는 H2Orestart 확장을 설치해야 HWP와 HWPX를 읽습니다.

### 포맷별 정확도와 속도

구조 점수는 본문, 표, 목록, 제목이 얼마나 살아남는지 측정한 값이고 100이 만점입니다. 속도는 문서 하나에 걸린 CPU 시간(ms)이고 낮을수록 빠릅니다. 모든 파서를 OCR 없이 돌렸습니다.

| 포맷 | 만든 문서: AtParser | 다른 파서 최고 | 실제 문서: AtParser | 다른 파서 최고 | 속도: AtParser | 가장 빠른 다른 파서 (2개 포맷 이상) |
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
| **평균** | **97.4** | | **81.7** | 66.9 | **2.2** | |

- **만든 문서:** 자체 생성기로 만든 1,679개라 정답이 정확합니다. PDF의 3분의 1은 스캔본이라 OCR 없이는 어떤 파서도 읽지 못합니다.
- **실제 문서:** 웹과 공공데이터 포털에서 모은 1,334개입니다. 일곱 가지 표준 지표로 더 까다롭게 채점해 전체적으로 점수가 낮습니다.
- **속도:** 공개된 빌드(프로파일 최적화)로 CPU 코어 1개에서 측정했습니다(2026년 12월 31일). 포맷별 표는 AtParser와 속도가 가까운 파서를 문서 60개(CSV와 TXT는 30개)의 기하평균으로, 느린 파서는 문서 10개로 비교했습니다. 전체 평균과 차트, 비교표는 모든 파서를 같은 문서 10개로 측정한 포맷별 중앙값입니다. 프로그램 시작 시간은 뺐지만, 파일마다 새로 켜야 하는 Tika, LibreOffice, officeparser, kordoc은 포함했습니다. 평균은 기하평균입니다.
- **한 포맷 전용 도구:** PDF의 pypdfium2(4.4ms)와 HTML의 inscriptis(2.3ms)는 AtParser보다 빠르지만 구조는 덜 살립니다.
- **XLS:** 도형이 든 파일은 LibreOffice가 있어야 합니다. 설치하면 점수가 96.7에서 99.7로 오릅니다.

### 파서끼리 일대일 비교

두 파서가 모두 읽는 포맷만 비교했습니다. 정확도는 실제 문서 기준입니다.

| 파서 | 공통 포맷 | AtParser 점수 | 상대 점수 | AtParser (ms) | 상대 (ms) |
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

### 검색

맞는 대목을 찾은 비율입니다. 제목, 표의 행, 목록 단계까지 맞아야 정답으로 쳤습니다. 질문은 5,532개이고, 임베딩 모델은 모두 BGE-M3를 썼습니다.

| 포맷 | 첫 결과가 정답: AtParser | 다른 파서 최고 | 상위 5개 안: AtParser | 다른 파서 최고 |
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

첫 결과 기준으로 19개 포맷 중 16개에서 1위 또는 공동 1위이고, 나머지도 차이가 1.9점 이내입니다. 문서 이름 표시를 빼면 11개입니다. 12월 31일에 정답의 오류를 바로잡고 모든 파서를 다시 채점했습니다. 제목 문제를 중심으로 정답 340개를 고쳤고, 답이 둘 이상 맞는 14문제를 4,650문제에서 뺐습니다. 그 뒤 2위였던 네 포맷(HWP, ODT, RTF, Markdown)은 차이가 진짜인지 보려고 표 문제 위주로 896문제를 더 만들어 다시 비교했습니다. 나머지 15개 포맷은 다시 시험하지 않았습니다. 네 포맷의 점수는 기존 문제와 새 문제를 합치고 문제 유형의 비율을 다른 포맷과 맞춘 값이며, 단순 평균에서도 앞설 때만 1위로 셌습니다. 그 결과 HWP가 1위가 됐습니다. HWP를 포함해 네 포맷 모두 차이는 우연 범위 안입니다. CSV의 공동 1위는 뺀 문제 중 3개에 달려 있습니다. Docling이 네 포맷에서 LibreOffice를 쓰기 때문에 이 시험은 LibreOffice를 설치한 상태로 했습니다. AtParser는 도형이 든 XLS에만 쓰며, 없으면 XLS가 84.0입니다.

### OCR을 합친 결과: 세 가지 방식, 모든 포맷

그림이 든 문서로 측정했고, 정답에 그림 속 글자도 들어 있습니다. `P`는 `parser`, `I`는 `image`, `H`는 `page_hybrid`입니다.

| 포맷 | 구조 P | I | H | 그림 속 글자 P | I | H | 첫 결과 정답 P | I | H |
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

### AtParser에 어떤 OCR 모델을 붙이는 게 좋을까요?

파서와 합치는 방식은 그대로 두고 OCR 모델만 바꿨습니다. 문서 4,800개, 질문 68,288개입니다.

| OCR 모델 | 구조 점수 | 첫 결과가 정답 | 상위 5개 안에 정답 |
|---|---:|---:|---:|
| **AtOCR** (0.85B) | **98.7** | **57.9** | **89.0** |
| OvisOCR3 (0.85B) | 97.6 | 56.3 | 87.4 |
| PaddleOCR-VL (0.9B) | 97.3 | 56.0 | 86.6 |
| MinerU2.5 (1.2B) | 96.8 | 55.5 | 85.9 |

### 실제 HWP 문서

별도로 새로 모은 정부 보도자료로 측정했습니다.

| AtParser | kordoc | hwp-hwpx-parser | unhwp | LibreOffice | pyhwp | Tika |
|---:|---:|---:|---:|---:|---:|---:|
| **83.4** | 52.4 | 45.7 | 45.4 | 44.1 | 43.4 | 36.5 |

## 평가 데이터

| 시험 | 문서 | 질문 | 내용 | 정답을 만든 방법 |
|---|---:|---:|---|---|
| 구조, 만든 문서 | 1,679 | – | 20개 포맷, 포맷마다 최대 90개. 보고서, 신청서, 공고, 발표자료, 표, 메일. 한국어, 영어, 중국어, 일본어 | 생성기가 직접 기록 |
| 구조, 실제 문서 | 1,334 | – | 20개 포맷, 포맷마다 약 67개. 한국어와 영어. 통계표, 서식, 설명서, 논문, 공고, 법령, 발표자료, 메일 | AI 모델이 작성하고 원본과 대조한 뒤 고정 |
| 검색 | 1,649 | 5,532 | 19개 포맷. 본문, 표, 목록, 제목을 묻는 질문 | 생성기가 직접 기록 |
| 세 가지 방식 | 1,769 | 9,411 | 차트, 표, 화면 캡처, 스캔본이 그림으로 든 문서 | 생성기가 직접 기록 |
| OCR 모델 비교 | 4,800 | 68,288 | 그림이 든 문서 두 세트, 따로 제작 | 생성기가 직접 기록 |
| 새 실제 문서 | 140 | – | 나중에 모은 HWP와 MSG | AI 모델이 두 번 옮겨 적고 비교 |

- **실제 문서의 출처:** Common Crawl, 한국·영국·아일랜드·캐나다·호주의 공공데이터 포털, Zenodo, 오픈소스 도구의 시험 파일, 공개 메일 모음, 저작권이 끝난 책
- **공정성:** 시험 정답으로 파서를 조정하지 않았습니다. 모든 파서에 같은 파일을 주고 결과도 같은 방식으로 정리했으며, 지원하는 포맷만 채점했습니다. 오류가 나거나 빈 결과가 나오면 0점입니다. 실제 문서 시험의 예외는 두 가지입니다. 엑셀 1개(파서 5개)와 전자책 2개(파서 1개)는 채점이 너무 오래 걸려 해당 파서의 평균에서 뺐습니다.
- **한계:** 시험을 저희가 직접 만들었고, 만든 문서에는 저희가 생각하는 좋은 문서 기준이 들어 있습니다. 가지고 계신 파일로도 확인해 보세요. MinerU는 속도를 측정하지 않아 속도 비교에 없습니다.
- **비공개 이유:** 실제 문서는 저작권이 원작자에게 있고 개인정보가 든 것도 있어, 결과만 공개합니다.

## 따로 설치하는 프로그램

| 프로그램 | 필요한 경우 |
|---|---|
| LibreOffice | HWP 3.x, 도형이 든 XLS, 오피스 파일에 `page_hybrid`를 쓸 때. `PATH`에 없으면 `ATPARSER_SOFFICE=/path/to/soffice`로 지정합니다. 없으면 AtParser가 쪽을 직접 그리는데 정확도가 조금 떨어집니다 |
| Poppler | PDF에 `image`나 `page_hybrid`를 쓸 때 |
| Chromium | HTML과 메일에 `page_hybrid`를 쓸 때 |

## 라이선스

AtParser는 [PolyForm Noncommercial License 1.0.0](LICENSE)을 따르는 **소스 공개(source-available)** 소프트웨어입니다. 비상업 목적이면 자유롭게 읽고 고치고 나눌 수 있습니다.

| 누가, 어디에 | 비용 |
|---|---|
| 상업 목적이 없는 개인 프로젝트, 공부, 취미 | 무료 |
| 학교, 공공 연구기관, 자선단체, 정부 기관 | 무료 |
| 회사 사업 등 상업 목적으로 사용 | [유료 라이선스](COMMERCIAL.md) |
| 유료 제품이나 서비스에 포함 | [유료 라이선스](COMMERCIAL.md) |

[AtOCR](https://github.com/atdev-company/AtOCR)은 별개이며 회사에서도 무료입니다(Apache 2.0). 상업용 라이선스는 파서에만 필요합니다.

**상업용 라이선스, 시험 사용, 문의: atdev@atdev.co.kr**

이 표는 요약이며 [라이선스 원문](LICENSE)이 우선합니다. 외부 자료는 각자의 라이선스를 따릅니다: [THIRD_PARTY_NOTICES](THIRD_PARTY_NOTICES)

“본 제품은 한글과컴퓨터의 ᄒᆞᆫ글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.”

Copyright (c) 2026 주식회사 앳데브 (ATDEV) · https://www.atdev.co.kr

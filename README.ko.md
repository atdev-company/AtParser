<h1 align="center">AtParser</h1>

<p align="center"><b>20개 문서 포맷을 깔끔한 마크다운으로. RAG를 위해 만들었습니다.</b><br>
워드, 엑셀, 파워포인트, PDF, 한글, 메일, 웹 문서까지. 함수 하나로, GPU 없이, 몇 밀리초 만에 변환합니다.</p>

<p align="center"><a href="README.md">English</a> · <b>한국어</b> · <a href="#빠른-시작">빠른 시작</a> · <a href="#atparser--atocr">AtOCR과 함께 쓰기</a> · <a href="#벤치마크">벤치마크</a> · <a href="#라이선스">라이선스</a></p>

> **스캔본과 그림도 읽어야 하나요?** 저희가 공개한 0.85B OCR 모델 **[AtOCR](https://github.com/atdev-company/AtOCR)**(Apache 2.0)과 함께 쓰세요. 파일에 저장된 내용은 AtParser가, 눈에만 보이는 내용은 AtOCR이 읽고, AtParser가 둘을 마크다운 하나로 합칩니다. [함께 쓰는 방법](#atparser--atocr)

<table>
<tr>
<td width="25%" valign="top"><b>1. 자체 시험 구조 점수 1위</b><br><br>공개 파서 20여 개와 비교해 <b>20개 포맷 중 17개 1위</b>, 2개 공동 1위</td>
<td width="25%" valign="top"><b>2. 표가 표로 남습니다</b><br><br>병합된 칸과 여러 줄 머리글까지 유지합니다. XLSX <b>99.9</b>(다음 87.0), PPT <b>98.1</b>(다음 74.1)</td>
<td width="25%" valign="top"><b>3. 한글 파일에 강합니다</b><br><br>한컴오피스 없이 HWP <b>98.6</b>, HWPX <b>99.1</b>. 실제 정부 문서에서도 <b>83</b>점으로 다음 파서는 52점</td>
<td width="25%" valign="top"><b>4. 빠릅니다</b><br><br><b>20개 포맷 중 15개에서 가장 빠름</b>. 엑셀 <b>1.8ms</b>, 워드 3ms(CPU 시간)</td>
</tr>
<tr>
<td width="25%" valign="top"><b>5. RAG를 위해 만들었습니다</b><br><br>제목, 표의 행, 목록까지 맞아야 정답인 검색 시험에서 <b>19개 포맷 중 17개</b> 1위 또는 공동 1위</td>
<td width="25%" valign="top"><b>6. GPU가 필요 없습니다</b><br><br>일반 CPU에서 돌아갑니다. 무거운 일은 Rust가 하고, 파이썬으로 편하게 씁니다</td>
<td width="25%" valign="top"><b>7. OCR로 더 강해집니다</b><br><br><a href="https://github.com/atdev-company/AtOCR">AtOCR</a>을 붙이면 스캔본이 섞인 PDF의 구조 점수가 64.6에서 <b>89.0</b>으로 오릅니다</td>
<td width="25%" valign="top"><b>8. 비상업용은 무료</b><br><br>소스를 읽고 고치고 나눌 수 있습니다. <a href="COMMERCIAL.md">상업용은 유료 라이선스</a>가 필요합니다</td>
</tr>
</table>

<sub>모든 수치는 2026년 12월에 저희가 직접 쟀고, 대부분 직접 만든 문서로 시험했습니다. 자세한 내용과 다른 파서가 앞선 포맷은 [벤치마크](#벤치마크)에 있습니다.</sub>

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

실제 결과에는 소제목 아래에 `<!-- document: ... -->` 표시도 들어갑니다. 문서 이름을 적어 두어, 검색용으로 잘라낸 조각도 어느 문서에서 왔는지 알 수 있습니다. `--context-marks off`로 끌 수 있습니다.

## 빠른 시작

리눅스, Python 3.12, Rust가 필요합니다.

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

명령어를 쓰면 `out/`에 마크다운 파일과 JSON 파일이 만들어집니다. 다른 옵션은 `atparser --help`로 볼 수 있습니다. Rust 모듈을 빌드하지 않으면 순수 파이썬으로 돌아가며 더 느립니다.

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

<sub>그림이 든 문서를 직접 만들어 2026년 12월에 쟀습니다. 여기서는 그림 속 글자까지 정답에 들어 있어 아래 파서 비교표와 점수가 다릅니다.</sub>

```sh
pip install vllm==0.27.1 transformers==5.19.0 rapidfuzz
hf download atdev-company/AtOCR --local-dir atocr-model
atparser report.pdf out/ --mode page_hybrid --model atocr-model
```

```python
from atparser import to_markdown

print(to_markdown("report.pdf", mode="page_hybrid", model="atocr-model"))
```

쾌적한 속도로 쓰려면 NVIDIA GPU가 필요합니다. 처음 켤 때는 vLLM이 모델을 준비하느라 2~3분 걸립니다. 실행 코드(`src/atocr`, AtParser 라이선스 적용)는 파서에 들어 있으니 모델 가중치만 내려받으세요. 같은 환경에 `atocr` 패키지를 함께 설치하지 **마세요**. vLLM이 다른 환경에 있으면 `ATPARSER_MOPD_PYTHON`에 그 환경의 파이썬을 지정하면 됩니다. AtOCR은 [GitHub](https://github.com/atdev-company/AtOCR)와 [Hugging Face](https://huggingface.co/atdev-company/AtOCR)에 있습니다.

## 벤치마크

### 구조 점수

본문, 표, 목록, 제목이 얼마나 살아남는지 잽니다. 100이 만점이고 OCR은 쓰지 않습니다.

| 포맷 | AtParser | 가장 좋은 다른 파서 | |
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

<sub>시험 문서와 정답은 저희가 직접 만들었으니, 가지고 계신 파일로도 확인해 보세요. PDF의 3분의 1은 스캔본이라 OCR 없이는 어떤 파서도 읽을 수 없습니다. 실제 HWP 점수(83 대 52)는 정부 보도자료로 쟀고, 정답은 AI 모델이 옮겨 적었습니다.</sub>

### 속도

마크다운이나 글자를 돌려줄 때까지 문서 한 개에 걸린 CPU 시간(ms)입니다. 낮을수록 빠릅니다.

| 포맷 | AtParser | 가장 빠른 다른 파서 | |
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

<sub>2026년 12월 30일 측정. 포맷마다 문서 10개의 중앙값, CPU 코어 1개, 프로그램 시작 시간 제외. HWP, HWPX, PDF, HTML은 더 가벼운 파서가 빠르지만, 구조는 AtParser가 더 많이 살립니다.</sub>

### 검색

제목, 표의 행, 목록 단계까지 맞는 대목이 첫 번째로 나오는 비율을 쟀습니다. 19개 포맷 중 17개에서 1위 또는 공동 1위이고, 마크다운과 CSV는 조금 뒤집니다. 문서 이름 표시를 빼면 19개 중 14개가 1위입니다.

## 따로 설치하는 프로그램

| 프로그램 | 필요한 경우 |
|---|---|
| LibreOffice | HWP 3.x, 일부 옛 오피스 파일, `page_hybrid` |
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

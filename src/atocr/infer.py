# SPDX-FileCopyrightText: Copyright (c) 2026 주식회사 앳데브 (ATDEV) (https://www.atdev.co.kr)
# SPDX-License-Identifier: PolyForm-Noncommercial-1.0.0
"""Turns page images into Markdown with vLLM."""
import os

AIO_PROMPT_V4STD12 = '\nConvert this page image into one complete Markdown document. You do not know in advance what the page contains: it may be a scan, a photo, a screenshot, a slide, a form or any mix of these, in any language and any orientation. Read the whole page in natural reading order and render every element in the matching format: text as Markdown with headings, lists and paragraphs, transcribed exactly as written (do not translate, summarize or invent text); formulas as LaTeX ($...$ inline, $$...$$ display, with a printed equation number written inside the block as \\tag{n}); tables as HTML <table> with rowspan/colspan, keeping nested tables inside their cells, a printed table title as <caption>...</caption> as the first child of the table (a title printed below the table is also written as the first child, as <caption data-position="below">...</caption>), and table notes printed right below it as <footnote>...</footnote> after </table>; charts as <figure data-type="chart"> with any text printed in the chart in <picture_text>...</picture_text>, the data as an HTML table and a <picture_description> stating what it shows; diagrams, flowcharts and org charts as <figure data-type="flow_chart"> with the text inside in <picture_text> and a short <picture_description>; photos, illustrations, infographics, maps, stamps, signatures, logos and QR codes as <figure data-type="..."> (natural_image, infographic, map, stamp, signature, logo, qr_code, bar_code or other) with any text inside in <picture_text> and a short <picture_description>; a figure title printed on the page (Figure 1, 图1, 그림 1 ...) goes inside the figure as <figcaption>...</figcaption>, as its first child when the title is printed above the figure and as its last child when it is printed below; text and chart tables inside a figure keep their printed order; form checkboxes as <checkbox_selected>text</checkbox_selected> (checked: ☑ ☒) or <checkbox_unselected>text</checkbox_unselected> (empty: ☐ □) with the printed label as the text, while a bullet glyph in front of a sentence stays plain text; running page headers as <page_header>...</page_header>, page footers as <page_footer>...</page_footer> and page numbers as <page_number>...</page_number>. If the page has only one kind of content, output just that. Output each element once and never repeat content.'
AIO_PROMPT = AIO_PROMPT_V4STD12


class Parser:
    def __init__(self, model, max_tokens=16384, gpu_mem=0.8, max_num_seqs=128, min_pixels=448 * 448,
                 max_pixels=2880 * 2880, temperature=0.0, prompt=AIO_PROMPT):
        from vllm import LLM, SamplingParams
        import torch
        import time
        want = gpu_mem
        for attempt in range(30):
            free, total = torch.cuda.mem_get_info()
            cap = free / total - 0.04
            gpu_mem = want
            if gpu_mem > cap:
                print(f"[infer] gpu_mem {gpu_mem:.2f} > free {free / total:.2f}; clamping to {cap:.2f}", flush=True)
                gpu_mem = max(cap, 0.12)
            try:
                self.llm = LLM(model=model, tensor_parallel_size=1, gpu_memory_utilization=gpu_mem,
                               max_num_seqs=max_num_seqs, gdn_prefill_backend="triton", limit_mm_per_prompt={"image": 1},
                               max_model_len=int(os.environ.get("ATOCR_MAX_MODEL_LEN", "32768")))
                break
            except (RuntimeError, ValueError) as e:
                if attempt == 29:
                    raise
                print(f"[infer] engine init failed ({str(e)[:80]}); retry {attempt + 1} in 120s", flush=True)
                time.sleep(120)
        self.prompt = self.format_prompt(prompt)
        self.sp = SamplingParams(max_tokens=max_tokens, temperature=temperature)
        self.mm_kwargs = {"images_kwargs": {"min_pixels": min_pixels, "max_pixels": max_pixels}}

    def format_prompt(self, prompt):
        return self.llm.get_tokenizer().apply_chat_template(
            [{"role": "user", "content": [{"type": "image"}, {"type": "text", "text": prompt}]}],
            tokenize=False, add_generation_prompt=True, enable_thinking=False)

    def parse(self, images, sp=None, *, instruction=None):
        prompt = self.prompt if instruction is None else self.format_prompt(instruction)
        reqs = [{"prompt": prompt, "multi_modal_data": {"image": im}, "mm_processor_kwargs": self.mm_kwargs}
                for im in images]
        outs = self.llm.generate(reqs, sp or self.sp, use_tqdm=False)
        res = [(o.outputs[0].text, o.outputs[0].finish_reason, len(o.outputs[0].token_ids)) for o in outs]
        return res

    def parse_rescue(self, images, rep_penalty):
        from vllm import SamplingParams
        res = self.parse(images)
        bad = [i for i, r in enumerate(res) if r[1] == "length"]
        if bad and rep_penalty > 1.0:
            sp = SamplingParams(max_tokens=self.sp.max_tokens, temperature=0.0, repetition_penalty=rep_penalty)
            for i, r in zip(bad, self.parse([images[i] for i in bad], sp)):
                if r[1] == "stop" or len(clean_truncated_repeats(r[0])) > len(clean_truncated_repeats(res[i][0])):
                    res[i] = (r[0], r[1] + "_rescued", r[2])
        return res

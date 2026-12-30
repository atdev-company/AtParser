"""Private local worker process of the page OCR."""
import hashlib
import json
import os
from pathlib import Path
import sys

PROMPT = "e501e2d6d4a381511e5497e58c3b5d6a2b0c4fbd771529e42fc6167daaafd661"


def load(model, src, gpu_mem, batch_size):
    if src:
        sys.path.insert(0, src)
    os.environ["ATOCR_AIO_PROMPT"] = "v4std12"
    from atocr.infer import AIO_PROMPT, AIO_PROMPT_V4STD12, Parser
    if AIO_PROMPT != AIO_PROMPT_V4STD12 or hashlib.sha256(AIO_PROMPT.encode()).hexdigest() != PROMPT:
        raise RuntimeError("The installed atocr prompt is not the expected one (v4std12)")
    want = os.environ.get("ATPARSER_MOPD_SHA256")
    if want:
        digest = hashlib.sha256()
        with (Path(model) / "model.safetensors").open("rb") as f:
            for buf in iter(lambda: f.read(8 * 1024 * 1024), b""):
                digest.update(buf)
        if digest.hexdigest() != want.strip().lower():
            raise ValueError("The weights do not match ATPARSER_MOPD_SHA256")
    if os.environ.get("ATPARSER_MOPD_DEVICE") == "cpu":
        return CPUParser(model, AIO_PROMPT)
    return Parser(model, prompt=AIO_PROMPT, gpu_mem=float(gpu_mem), max_tokens=16384,
                  temperature=0.0, max_num_seqs=int(batch_size))


class CPUParser:
    def __init__(self, path, prompt):
        sys.modules["causal_conv1d"] = sys.modules["fla"] = None
        import torch
        from transformers import AutoProcessor, Qwen3_5ForConditionalGeneration
        torch.set_num_threads(int(os.environ.get("OMP_NUM_THREADS", 4)))
        self.engine = Qwen3_5ForConditionalGeneration.from_pretrained(
            path, local_files_only=True, dtype=torch.bfloat16).eval()
        self.processor = AutoProcessor.from_pretrained(path, local_files_only=True)
        self.processor.tokenizer.padding_side = "left"
        self.prompt = self.format_prompt(prompt)

    def format_prompt(self, prompt):
        return self.processor.apply_chat_template(
            [{"role": "user", "content": [{"type": "image"}, {"type": "text", "text": prompt}]}],
            tokenize=False, add_generation_prompt=True, enable_thinking=False)

    def parse(self, images, penalty=1.0, *, instruction=None, limit=16384):
        import torch
        prompt = self.prompt if instruction is None else self.format_prompt(instruction)
        inputs = self.processor(text=[prompt] * len(images), images=images, padding=True, return_tensors="pt",
                                images_kwargs={"size": {"shortest_edge": 448**2, "longest_edge": 2880**2}})
        with torch.inference_mode():
            out = self.engine.generate(**inputs, max_new_tokens=limit, do_sample=False, repetition_penalty=penalty)
        eos = self.engine.generation_config.eos_token_id
        eos = {eos} if isinstance(eos, int) else set(eos)
        for row in out[:, inputs.input_ids.shape[1]:].tolist():
            n = next((i for i, tok in enumerate(row) if tok in eos), len(row))
            yield self.processor.decode(row[:n], skip_special_tokens=True), "stop" if n < len(row) else "length", n


def sheet(im):
    from PIL import Image
    short = -(-max(im.size) // 200)
    if min(im.size) >= short:
        return im
    paper = Image.new("RGB", tuple(max(v, short) for v in im.size), "white")
    paper.paste(im, ((paper.width - im.width) // 2, (paper.height - im.height) // 2))
    return paper


def recognize(reader, images):
    from atocr.std1 import validate_std1
    images = [sheet(im) for im in images]
    try:
        answers = list(reader.parse(images))
    except ValueError as exc:
        if len(images) == 1:
            return [dict(raw="", finish="refused", ntok=0, violations=[str(exc)])]
        return [recognize(reader, [im])[0] for im in images]
    result = []
    for raw, finish, ntok in answers:
        result.append(dict(raw=raw, finish=finish, ntok=ntok, violations=validate_std1(raw.strip())))
    failed = [i for i, r in enumerate(result) if r["finish"] == "length"]
    if failed:
        if isinstance(reader, CPUParser):
            sp = 1.05
        else:
            from vllm import SamplingParams
            sp = SamplingParams(max_tokens=16384, temperature=0.0, repetition_penalty=1.05)
        for i, (raw, finish, ntok) in zip(failed, reader.parse([images[i] for i in failed], sp)):
            retry = dict(raw=raw, finish=finish + "_rescued", ntok=ntok, violations=validate_std1(raw.strip()))
            if finish == "stop":
                result[i] = dict(retry, initial=result[i])
            else:
                result[i]["retry"] = retry
    return result


def say(reader, images, question, limit):
    try:
        if isinstance(reader, CPUParser):
            answers = list(reader.parse(images, instruction=question, limit=limit))
        else:
            from vllm import SamplingParams
            answers = reader.parse(images, SamplingParams(max_tokens=limit, temperature=0.0), instruction=question)
    except ValueError:
        if len(images) == 1:
            return [dict(raw="", finish="refused", ntok=0)]
        return [say(reader, [im], question, limit)[0] for im in images]
    return [dict(raw=raw, finish=finish, ntok=ntok) for raw, finish, ntok in answers]


def main():
    reply = os.fdopen(os.dup(1), "w", encoding="utf-8")
    os.dup2(2, 1)
    try:
        from PIL import Image
        reader = load(*sys.argv[1:])
        for line in sys.stdin:
            temp, n, *question = json.loads(line)
            images = []
            for i in range(n):
                with Image.open(Path(temp) / f"{i}.png") as im:
                    images.append(im.convert("RGB"))
            result = say(reader, images, *question) if question else recognize(reader, images)
            (Path(temp) / "result.json").write_text(json.dumps(result, ensure_ascii=False), encoding="utf-8")
            print('{"ok":true}', file=reply, flush=True)
            del images, result
    except Exception as exc:
        print(json.dumps({"error": f"MOPD {type(exc).__name__}: {exc}"}), file=reply, flush=True)
        raise


if __name__ == "__main__":
    main()

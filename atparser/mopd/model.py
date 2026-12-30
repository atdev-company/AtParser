"""Lazy runtime of the local page OCR model."""
from contextlib import suppress
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading


class MOPD:
    def __init__(self, path=None, *, python=None, src=None, gpu_mem=None, batch_size=8, device=None):
        path = path or os.getenv("ATPARSER_MOPD_MODEL")
        if not path:
            raise ValueError("Point ATPARSER_MOPD_MODEL or model= at the directory of the page OCR model (weights are not part of this package).")
        self.path = Path(path).expanduser().resolve()
        if not (self.path / "model.safetensors").is_file():
            raise ValueError(f"Missing model.safetensors in {self.path}")
        self.python = python or os.getenv("ATPARSER_MOPD_PYTHON") or sys.executable
        self.src = src or os.getenv("ATPARSER_ATOCR_SRC")
        self.gpu_mem = float(os.getenv("ATPARSER_MOPD_GPU_MEM", "0.12") if gpu_mem is None else gpu_mem)
        if not 0 < self.gpu_mem <= 0.85 or not isinstance(batch_size, int) or not 1 <= batch_size <= 32:
            raise ValueError("Expected 0 < gpu_mem <= 0.85 and 1 <= batch_size <= 32")
        self.device = device or os.getenv("ATPARSER_MOPD_DEVICE", "cuda")
        if self.device not in {"cuda", "cpu"}:
            raise ValueError("MOPD device must be cuda or cpu")
        self.batch_size = batch_size
        self.limit = float(os.getenv("ATPARSER_MOPD_TIMEOUT") or (1800 if self.device == "cuda" else 0))
        self._worker = None
        self._lock = threading.RLock()

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        self.close()

    def close(self):
        with self._lock:
            p, self._worker = self._worker, None
            if p is not None:
                with suppress(BrokenPipeError):
                    p.stdin.close()
                try:
                    p.wait(timeout=30)
                except subprocess.TimeoutExpired:
                    p.terminate()
                    p.wait(timeout=10)
                finally:
                    p.stdout.close()

    def _start(self):
        env = dict(os.environ, ATOCR_AIO_PROMPT="v4std12", ATOCR_MAX_MODEL_LEN="32768",
                   HF_HUB_OFFLINE="1", VLLM_WORKER_MULTIPROC_METHOD="spawn", PYTHONUTF8="1")
        env["ATPARSER_MOPD_DEVICE"] = self.device
        if self.device == "cpu":
            env.update(CUDA_VISIBLE_DEVICES="", TOKENIZERS_PARALLELISM="false")
        src = self.src
        if not src:
            src = next((p / "src" for p in Path(__file__).resolve().parents
                        if (p / "src/atocr/infer.py").is_file()), "")
        self._worker = subprocess.Popen(
            [self.python, "-I", "-B", str(Path(__file__).with_name("worker.py")),
             str(self.path), str(src), str(self.gpu_mem), str(self.batch_size)],
            env=env, text=True, encoding="utf-8", stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def _answer(self, p):
        late = []
        timer = threading.Timer(self.limit, lambda: (late.append(True), p.kill()))
        if self.limit:
            timer.start()
        try:
            response = p.stdout.readline()
        finally:
            timer.cancel()
        if late:
            raise RuntimeError(f"MOPD worker gave no answer for {self.limit:.0f} s (ATPARSER_MOPD_TIMEOUT) and was stopped.")
        if not response:
            raise RuntimeError("MOPD worker exited. Check the OCR Python environment and GPU.")
        return json.loads(response)

    @property
    def says(self):
        return type(self).say is not MOPD.say or type(self).read is MOPD.read

    def read(self, images):
        return self._ask(images)

    def say(self, images, question, limit=200):
        return self._ask(images, question, limit)

    def _ask(self, images, *question):
        if not images:
            return []
        with self._lock, tempfile.TemporaryDirectory(prefix="mopd_") as temp:
            if self._worker is None:
                self._start()
            p = self._worker
            for i, image in enumerate(images):
                image.save(Path(temp) / f"{i}.png", format="PNG", compress_level=1)
            try:
                with suppress(BrokenPipeError):
                    p.stdin.write(json.dumps([temp, len(images), *question]) + "\n")
                    p.stdin.flush()
                status = self._answer(p)
                if status.get("error"):
                    raise RuntimeError(status["error"])
                results = json.loads((Path(temp) / "result.json").read_bytes())
                if len(results) != len(images):
                    raise RuntimeError("MOPD returned an unexpected number of pages")
                return results
            except BaseException:
                self.close()
                raise

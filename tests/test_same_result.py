"""Deterministic output."""
import os
from pathlib import Path
import subprocess
import sys
import unittest

ROOT = Path(__file__).resolve().parents[1]
CODE = """
import random
from atparser.mopd import salvage
words = [a + b for a in ("har", "cra", "shi", "qua", "car", "pil") for b in ("bour", "ne", "pment", "ysi", "gol")]
out = []
for seed in (57, 73, 91):
    r = random.Random(seed)
    lines = [" ".join(r.choices(words, k=6)) for _ in range(90)]
    base = lines[-80:]
    for _ in range(20):
        line = r.choice(base).split()
        line[r.randrange(6)] = r.choice(words)
        lines.append(" ".join(line))
    text = "\\n".join(lines)
    out.append(salvage._echo(text, len(text), False))
print(out)
"""


class Order(unittest.TestCase):
    def test_where_a_loop_is_cut(self):
        results = {subprocess.run([sys.executable, "-B", "-c", CODE], capture_output=True, text=True, check=True, cwd=ROOT,
                                  env=dict(os.environ, PYTHONHASHSEED=str(seed), PYTHONPATH=str(ROOT))).stdout for seed in range(1, 5)}
        self.assertEqual(len(results), 1)


if __name__ == "__main__":
    unittest.main()

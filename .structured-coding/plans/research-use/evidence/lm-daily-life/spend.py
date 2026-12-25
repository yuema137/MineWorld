"""Cumulative gpt-5.6-luna spend of LDL's live check and Gate 1: every call recorded in <DIR>/*/calls.jsonl, at US$0.20 /
US$1.20 per 1M input / output tokens (OpenAI pricing page, read 2026-11-29, as every luna row of the spend ledger).

Usage: spend.py DIR [--usd]   (`--usd` prints only the dollar figure)
"""

import json
import sys
from pathlib import Path

IN, OUT = 0.20 / 1e6, 1.20 / 1e6
here = Path(sys.argv[1])
calls = tin = tout = 0
for path in sorted(here.glob("*/calls.jsonl")) + sorted(here.glob("*/calls.jsonl.partial")):
    for line in path.read_text(encoding="utf-8").splitlines():
        try:
            usage = (json.loads(line).get("completion") or {}).get("usage")
        except json.JSONDecodeError:
            continue
        if usage:
            calls += 1
            tin += usage["input_tokens"]
            tout += usage["output_tokens"]
usd = tin * IN + tout * OUT
print(f"{usd:.4f}" if "--usd" in sys.argv else f"calls {calls}  input tokens {tin}  output tokens {tout}  cost ${usd:.4f}")

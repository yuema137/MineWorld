"""Cumulative gpt-5.6-luna spend of the exp-social-2 exploratory phase 2c: every call recorded in */calls.jsonl(.partial)
(each session keeps its own folder; spend-log/ holds copies and is not counted twice). Prices as in
_trial-a-final/run-luna/spend.py: $0.20 per 1M input tokens, $1.20 per 1M output tokens (OpenAI pricing page,
read 2026-11-29). `--usd` prints only the dollar figure."""
import json
import sys
from pathlib import Path

IN, OUT = 0.20 / 1e6, 1.20 / 1e6
here = Path(__file__).resolve().parent
paths = sorted(here.glob("*/calls.jsonl")) + sorted(here.glob("*/calls.jsonl.partial"))
calls = tin = tout = 0
for path in paths:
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
if "--usd" in sys.argv:
    print(f"{usd:.4f}")
else:
    print(f"calls {calls}  input tokens {tin}  output tokens {tout}  cost ${usd:.4f}")

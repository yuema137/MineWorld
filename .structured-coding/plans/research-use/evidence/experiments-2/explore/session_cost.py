"""One session's luna cost, calls and cost per LM seat-day, from its cassette (prices as spend.py: US$0.20 per 1M
input, US$1.20 per 1M output tokens). Compared with the operator-accepted measured basis US$0.015 per LM seat-day
(2026-12-11, CC-b Gate 1) and Gate 1's calls bound (26 per LM seat-day).

Usage: session_cost.py CALLS_JSONL LM_SEAT_DAYS
"""
import json
import sys

IN, OUT = 0.20 / 1e6, 1.20 / 1e6
BASIS, CALLS_BOUND = 0.015, 26


def main(path, seat_days):
    calls = tin = tout = 0
    finishes = {}
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            try:
                completion = json.loads(line).get("completion") or {}
            except json.JSONDecodeError:
                continue
            usage = completion.get("usage")
            if not usage:
                continue
            calls += 1
            tin += usage["input_tokens"]
            tout += usage["output_tokens"]
            finish = completion.get("finish", "?")
            finishes[finish] = finishes.get(finish, 0) + 1
    usd = tin * IN + tout * OUT
    per = usd / seat_days
    print(f"calls {calls}  input {tin}  output {tout}  cost ${usd:.4f}  finishes {finishes}")
    print(f"per LM seat-day: ${per:.4f} (basis ${BASIS}; {'within' if per <= BASIS else 'ABOVE'})  "
          f"calls {calls / seat_days:.1f} (bound {CALLS_BOUND}; {'within' if calls / seat_days <= CALLS_BOUND else 'ABOVE'})")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        raise SystemExit(__doc__)
    main(sys.argv[1], float(sys.argv[2]))

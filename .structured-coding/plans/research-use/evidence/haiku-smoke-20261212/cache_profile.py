"""Offline profile of a luna cassette (no network): how much of each request is the system message, how often
consecutive consults share a byte-identical system message, and the wall gap between them.

Usage: python cache_profile.py <calls.jsonl>
"""

import json
import statistics
import sys
from collections import defaultdict
from datetime import datetime


def main(path: str) -> None:
    rows = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            entry = json.loads(line)
            if "request" not in entry:
                continue
            request = entry["request"]
            messages = request["messages"]
            system = "".join(m["text"] for m in messages if m["role"] == "system")
            rest = "".join(m["text"] for m in messages if m["role"] != "system")
            schema = json.dumps(request.get("output_schema"), sort_keys=True)
            usage = entry["completion"]["usage"]
            rows.append(
                {
                    "system": system,
                    "rest": rest,
                    "schema": schema,
                    "at": datetime.strptime(entry["meta"]["recorded_at"], "%Y-%m-%dT%H:%M:%SZ"),
                    "in": usage["input_tokens"],
                    "out": usage["output_tokens"],
                }
            )
    n = len(rows)
    sys_bytes = [len(r["system"].encode()) for r in rows]
    rest_bytes = [len(r["rest"].encode()) for r in rows]
    share = [s / (s + r) for s, r in zip(sys_bytes, rest_bytes, strict=True)]
    print(f"calls={n}")
    print(f"mean input_tokens={statistics.mean(r['in'] for r in rows):.0f} "
          f"mean output_tokens={statistics.mean(r['out'] for r in rows):.0f}")
    print(f"system bytes: median={statistics.median(sys_bytes)} min={min(sys_bytes)} max={max(sys_bytes)}")
    print(f"rest bytes: median={statistics.median(rest_bytes)}")
    print(f"system share of request bytes: median={statistics.median(share):.2f}")
    distinct = len({r["system"] for r in rows})
    print(f"distinct system messages={distinct}")
    by_system = defaultdict(list)
    for r in rows:
        by_system[r["system"]].append(r)
    repeats = sum(len(v) - 1 for v in by_system.values())
    print(f"calls whose system message was sent before (ideal cache hits)={repeats} of {n}")
    gaps = []
    for group in by_system.values():
        times = sorted(r["at"] for r in group)
        gaps += [(b - a).total_seconds() for a, b in zip(times, times[1:], strict=False)]
    if gaps:
        within5 = sum(1 for g in gaps if g < 300)
        within60 = sum(1 for g in gaps if g < 3600)
        print(f"gaps between same-system calls: median={statistics.median(gaps):.0f}s "
              f"<5min={within5}/{len(gaps)} <60min={within60}/{len(gaps)}")
    pairs = defaultdict(list)
    for r in rows:
        pairs[(r["system"], r["schema"])].append(r)
    print(f"calls whose system+schema pair was sent before={sum(len(v) - 1 for v in pairs.values())} of {n}")


if __name__ == "__main__":
    main(sys.argv[1])

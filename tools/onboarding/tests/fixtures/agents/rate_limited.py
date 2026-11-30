"""A scripted agent stopped by a rate limit (ON-b C1, §3.7): it prints the events Claude Code 2.1.332's stream-json
schema has for one (a `rate_limit_event` whose status is `rejected`, then an error `result` with
`api_error_status` 429) and builds nothing. It appends one line to SANDBOX/work/starts.txt each time it starts.
It calls no model.

    python rate_limited.py SANDBOX
"""

from __future__ import annotations

import json
import sys
from pathlib import Path


def main(arguments: list[str]) -> int:
    sys.stdin.read()
    work = Path(arguments[0]) / "work"
    with (work / "starts.txt").open("a", encoding="utf-8") as starts:
        starts.write("started\n")
    for event in (
        {"type": "system", "subtype": "init", "model": "scripted-rate-limited"},
        {
            "type": "rate_limit_event",
            "rate_limit_info": {"status": "rejected", "rateLimitType": "five_hour"},
        },
        {
            "type": "result",
            "subtype": "error_during_execution",
            "is_error": True,
            "api_error_status": 429,
            "num_turns": 0,
            "total_cost_usd": 0.0,
        },
    ):
        print(json.dumps(event), flush=True)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

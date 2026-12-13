"""Haiku smoke check 5: prompt caching of the stable system prefix, on real decision requests.

Takes the first N requests of one seat from a recorded luna cassette (CC-b Gate 1, the experiments' cost basis), all
sharing one byte-identical system message, and sends them in order to claude-haiku-5-5 through the official SDK
(`max_retries=0`), as HB-a's adapter would: system as one text block with `cache_control: {"type": "ephemeral"}`,
`thinking: disabled`, the request's schema lowered by main's `lower_schema` into `output_config.format`, `max_tokens`
from the request. Prints per call: input / cache_creation / cache_read / output tokens and cost. Key from
ANTHROPIC_API_KEY (sourced by the caller); never printed.

Usage: python haiku_smoke_cache.py <calls.jsonl> <count>
"""

import json
import os
import sys
from collections import defaultdict

import anthropic
from mineworld_cognition.backend.strict_schema import lower_schema

MODEL = "claude-haiku-5-5"
P_IN, P_OUT = 0.10 / 1e6, 0.50 / 1e6
P_READ, P_WRITE = 0.1 * P_IN, 1.25 * P_IN


def first_group(path: str, count: int) -> list[dict]:
    groups: dict[str, list[dict]] = defaultdict(list)
    order: list[str] = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            entry = json.loads(line)
            if "request" not in entry:
                continue
            request = entry["request"]
            system = "".join(m["text"] for m in request["messages"] if m["role"] == "system")
            if system not in groups:
                order.append(system)
            groups[system].append(request)
    for system in order:
        if len(groups[system]) >= count:
            return groups[system][:count]
    raise SystemExit("no seat has enough requests")


def main(path: str, count: int) -> int:
    key = os.environ.get("ANTHROPIC_API_KEY")
    if not key:
        print("ANTHROPIC_API_KEY is not set", file=sys.stderr)
        return 2
    client = anthropic.Anthropic(
        api_key=key, base_url="https://api.anthropic.com", max_retries=0, timeout=60.0
    )
    total = 0.0
    for index, request in enumerate(first_group(path, count), start=1):
        system = "\n".join(m["text"] for m in request["messages"] if m["role"] == "system")
        messages = [
            {"role": m["role"], "content": m["text"]}
            for m in request["messages"]
            if m["role"] != "system"
        ]
        response = client.messages.create(
            model=MODEL,
            max_tokens=request["sampling"]["max_output_tokens"],
            system=[{"type": "text", "text": system, "cache_control": {"type": "ephemeral"}}],
            messages=messages,
            thinking={"type": "disabled"},
            output_config={
                "format": {"type": "json_schema", "schema": lower_schema(request["output_schema"])}
            },
        )
        u = response.usage
        written = u.cache_creation_input_tokens or 0
        read = u.cache_read_input_tokens or 0
        cost = u.input_tokens * P_IN + written * P_WRITE + read * P_READ + u.output_tokens * P_OUT
        uncached_cost = (u.input_tokens + written + read) * P_IN + u.output_tokens * P_OUT
        total += cost
        print(
            f"call {index}: stop={response.stop_reason} input={u.input_tokens} cache_write={written} "
            f"cache_read={read} output={u.output_tokens} cost={cost:.6f} (uncached {uncached_cost:.6f})"
        )
    print(f"total_cost_usd={total:.6f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1], int(sys.argv[2])))

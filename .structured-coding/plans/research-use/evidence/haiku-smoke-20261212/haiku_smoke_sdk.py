"""Haiku smoke check through the official `anthropic` SDK (design pr-haiku-backend, §smoke).

Reads ANTHROPIC_API_KEY from the environment (sourced by the caller); never prints it.
Two calls, each a miniature decision with the recalls-last key order and an `end` act:
  1. thinking disabled, effort low   (candidate pre-registered setting)
  2. thinking adaptive (default), effort low   (comparison: thinking-token overhead)
Prints only stop_reason, usage, cost, the answer text and the parsed key order.
"""

import json
import os
import sys

import anthropic

MODEL = "claude-haiku-5-5"
IN_PER_MTOK = 0.10
OUT_PER_MTOK = 0.50

SCHEMA = {
    "type": "object",
    "properties": {
        "act": {"type": "string", "enum": ["say", "wait", "go", "end"]},
        "say": {"type": "string"},
        "recalls": {"type": "array", "items": {"type": "string"}},
    },
    "required": ["act", "say", "recalls"],
    "additionalProperties": False,
}

SYSTEM = (
    "You are Alice, a barista in a small town cafe. You decide your next act. "
    "Answer with the JSON object only."
)
USER = (
    "It is 17:58. Bob has just said: 'Thanks, see you tomorrow!' and is walking to the door. "
    "You remember: Bob ordered a flat white this morning. Choose `end` if the conversation is over. "
    "List in `recalls` the memories you used."
)


def run(client: anthropic.Anthropic, label: str, **extra: object) -> float:
    response = client.messages.create(
        model=MODEL,
        max_tokens=512,
        system=SYSTEM,
        messages=[{"role": "user", "content": USER}],
        **extra,
    )
    usage = response.usage
    cost = usage.input_tokens * IN_PER_MTOK / 1e6 + usage.output_tokens * OUT_PER_MTOK / 1e6
    kinds = [block.type for block in response.content]
    text = "".join(block.text for block in response.content if block.type == "text")
    print(f"--- {label}")
    print(f"stop_reason={response.stop_reason} blocks={kinds}")
    print(f"input_tokens={usage.input_tokens} output_tokens={usage.output_tokens} cost_usd={cost:.6f}")
    print(f"text={text}")
    if response.stop_reason == "end_turn":
        parsed = json.loads(text)
        print(f"key_order={list(parsed)}")
    return cost


def main() -> int:
    key = os.environ.get("ANTHROPIC_API_KEY")
    if not key:
        print("ANTHROPIC_API_KEY is not set", file=sys.stderr)
        return 2
    client = anthropic.Anthropic(
        api_key=key, base_url="https://api.anthropic.com", max_retries=0, timeout=60.0
    )
    fmt = {"format": {"type": "json_schema", "schema": SCHEMA}}
    total = run(
        client,
        "thinking=disabled effort=low",
        thinking={"type": "disabled"},
        output_config={"effort": "low", **fmt},
    )
    total += run(client, "thinking=adaptive effort=low", output_config={"effort": "low", **fmt})
    print(f"total_cost_usd={total:.6f}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

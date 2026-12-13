"""Haiku smoke check 4: as check 3, with the candidate pre-registered setting `thinking: disabled`.

main's adapter cannot send a thinking setting yet, so this wraps its `request_body` (scratch only, never
production): the body is main's plus `"thinking": {"type": "disabled"}`. It also sends the widest schema with
`recalls` moved last (#820's order). Key from ANTHROPIC_API_KEY via resolve_key; never printed.
"""

import asyncio
import json

import haiku_smoke_schema as base
from mineworld_cognition.backend import anthropic_messages
from mineworld_cognition.backend.anthropic_messages import AnthropicMessagesBackend
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import SOCIAL_CHOICE_SCHEMA, choice_schema
from mineworld_cognition.secrets import resolve_key

_original = anthropic_messages.request_body


def _with_thinking_off(config, request):
    body = _original(config, request)
    body["thinking"] = {"type": "disabled"}
    return body


anthropic_messages.request_body = _with_thinking_off


def recalls_last(schema):
    copy = json.loads(json.dumps(schema))
    props = copy["properties"]
    recalls = props.pop("recalls")
    props["recalls"] = recalls
    copy["required"] = [k for k in copy["required"] if k != "recalls"] + ["recalls"]
    return copy


async def main() -> None:
    config = BackendConfig(
        kind="anthropic",
        base_url="https://api.anthropic.com",
        model="claude-haiku-5-5",
        key_env="ANTHROPIC_API_KEY",
        request_timeout_s=60,
    )
    backend = AnthropicMessagesBackend(
        config, resolve_key("ANTHROPIC_API_KEY", None, backend="haiku-smoke")
    )
    wide = choice_schema(go=True, amount=True, sleep=True)
    total = await base.ask(backend, "off: SOCIAL_CHOICE_SCHEMA", SOCIAL_CHOICE_SCHEMA)
    total += await base.ask(backend, "off: choice_schema(go, amount, sleep)", wide)
    total += await base.ask(backend, "off: same, recalls last (#820)", recalls_last(wide))
    await backend.aclose()
    print(f"total_cost_usd={total:.6f}")


asyncio.run(main())

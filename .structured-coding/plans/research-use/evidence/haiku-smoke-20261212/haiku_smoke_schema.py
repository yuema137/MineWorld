"""Haiku smoke check 3: main's real decision schemas through main's native adapter (DEP-33).

Sends `SOCIAL_CHOICE_SCHEMA` and the widest `choice_schema(go=True, amount=True, sleep=True)` (nullable type
arrays, nested recall objects, maxLength/maxItems lowered by `strict_schema`) to claude-haiku-5-5, so the design
knows the server accepts the production schema shapes, and in which key order the answer comes back. Key from
ANTHROPIC_API_KEY via resolve_key; never printed.
"""

import asyncio
import json

from mineworld_cognition.backend.anthropic_messages import AnthropicMessagesBackend
from mineworld_cognition.backend.model import CompletionRequest, Message, Sampling
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import SOCIAL_CHOICE_SCHEMA, choice_schema
from mineworld_cognition.secrets import resolve_key

SYSTEM = (
    "You are Alice, who runs the cafe in Market Town. Decide your next act. "
    "Answer with one JSON object that follows the schema."
)
USER = (
    "It is 21:40 and the cafe has closed. You are at home. Bob, at the door of your home, says: "
    "'Good night, Alice.' Memory lines:\n"
    "[m1] This morning Bob paid 4 coins for a flat white.\n"
    "Places you can go: cafe, market, home.\n"
    "Acts: say (to a person present), go (to a listed place), sleep (minutes), nothing."
)


async def ask(backend: AnthropicMessagesBackend, label: str, schema: object) -> float:
    request = CompletionRequest(
        purpose="decide",
        messages=(Message(role="system", text=SYSTEM), Message(role="user", text=USER)),
        output_schema=schema,
        sampling=Sampling(temperature_milli=700, max_output_tokens=256),
    )
    result = await backend.complete(request)
    print(f"--- {label}: {type(result).__name__}")
    print(result.model_dump_json())
    usage = getattr(result, "usage", None)
    if usage is None:
        return 0.0
    if result.finish == "complete":
        print(f"key_order={list(json.loads(result.text))}")
    return usage.input_tokens * 0.10 / 1e6 + usage.output_tokens * 0.50 / 1e6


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
    total = await ask(backend, "SOCIAL_CHOICE_SCHEMA", SOCIAL_CHOICE_SCHEMA)
    total += await ask(
        backend, "choice_schema(go, amount, sleep)", choice_schema(go=True, amount=True, sleep=True)
    )
    await backend.aclose()
    print(f"total_cost_usd={total:.6f}")


asyncio.run(main())

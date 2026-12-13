"""Haiku smoke check through MineWorld's existing native adapter (DEP-33, backend/anthropic_messages.py).

One call, as main's adapter builds it today (anthropic-version 2023-06-01, temperature omitted, schema
lowered), so the design knows whether the merged adapter already reaches claude-haiku-5-5. The key comes
from ANTHROPIC_API_KEY (sourced by the caller) through resolve_key; it is never printed.
"""

import asyncio

from mineworld_cognition.backend.anthropic_messages import AnthropicMessagesBackend
from mineworld_cognition.backend.model import CompletionRequest, Message, Sampling
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.secrets import resolve_key

SCHEMA = {
    "type": "object",
    "properties": {
        "act": {"type": "string", "enum": ["say", "wait", "go", "end"]},
        "say": {"type": "string", "maxLength": 200},
        "recalls": {"type": "array", "items": {"type": "string"}, "maxItems": 3},
    },
    "required": ["act", "say", "recalls"],
}


async def main() -> None:
    config = BackendConfig(
        kind="anthropic",
        base_url="https://api.anthropic.com",
        model="claude-haiku-5-5",
        key_env="ANTHROPIC_API_KEY",
        request_timeout_s=60,
    )
    key = resolve_key("ANTHROPIC_API_KEY", None, backend="haiku-smoke")
    backend = AnthropicMessagesBackend(config, key)
    request = CompletionRequest(
        purpose="decide",
        messages=(
            Message(role="system", text="You are Alice, a barista. Answer with the JSON object only."),
            Message(
                role="user",
                text=(
                    "Bob says 'Thanks, see you tomorrow!' and walks to the door. You remember he ordered "
                    "a flat white this morning. Choose `end` if the conversation is over; list used "
                    "memories in `recalls`."
                ),
            ),
        ),
        output_schema=SCHEMA,
        sampling=Sampling(temperature_milli=700, max_output_tokens=512),
    )
    result = await backend.complete(request)
    await backend.aclose()
    print(type(result).__name__)
    print(result.model_dump_json())
    usage = getattr(result, "usage", None)
    if usage is not None:
        cost = usage.input_tokens * 0.10 / 1e6 + usage.output_tokens * 0.50 / 1e6
        print(f"cost_usd={cost:.6f}")


asyncio.run(main())

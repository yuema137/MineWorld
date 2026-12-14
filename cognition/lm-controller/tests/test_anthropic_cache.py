"""HB-a C1b: prompt caching of the system prefix, and the cache token counts in `Usage` (pr-haiku-backend.md D-H-11).

Every case runs over httpx2's mock transport: no socket is opened and no hosted API is reached. The usage numbers
are those of the design smoke check's calls 11 and 12 (`evidence/haiku-smoke-20261212/results.md`), and every
expected value is written out by hand.
"""

from __future__ import annotations

import json
from pathlib import Path

import httpx2
import pytest
from anthropic_support import Recorder, bounded_request, claude_config, write_table
from mineworld_sdk.wire.ids import EntityKey, JsonValue
from support import golden_request, run

from mineworld_cognition.backend.anthropic_messages import AnthropicMessagesBackend
from mineworld_cognition.backend.model import BackendFailure, Completion, Usage
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import ConfigError, load
from mineworld_cognition.gateway import Budget, Completed, ModelGateway

ALICE = EntityKey("alice")


def _reply(usage: dict[str, JsonValue]) -> bytes:
    return json.dumps(
        {
            "type": "message",
            "role": "assistant",
            "content": [{"type": "text", "text": '{"act":"say"}'}],
            "stop_reason": "end_turn",
            "usage": usage,
        }
    ).encode()


def _usage_of(usage: dict[str, JsonValue]) -> Completion | BackendFailure:
    backend = AnthropicMessagesBackend(
        claude_config(), None, transport=httpx2.MockTransport(Recorder(body=_reply(usage)))
    )

    async def session() -> Completion | BackendFailure:
        try:
            return await backend.complete(golden_request())
        finally:
            await backend.aclose()

    return run(session())


def test_a_cache_read_counts_toward_the_total_input() -> None:
    # Call 12: 1 369 uncached tokens after the mark, 1 154 read from the cache.
    answer = _usage_of(
        {
            "input_tokens": 1369,
            "cache_read_input_tokens": 1154,
            "cache_creation_input_tokens": 0,
            "output_tokens": 101,
        }
    )
    assert isinstance(answer, Completion)
    assert answer.usage == Usage(
        input_tokens=2523,
        output_tokens=101,
        estimated=False,
        cache_read_tokens=1154,
        cache_write_tokens=0,
    )


def test_a_cache_write_counts_toward_the_total_input() -> None:
    # Call 11: 1 346 uncached tokens, 1 154 written to the cache.
    answer = _usage_of(
        {
            "input_tokens": 1346,
            "cache_creation_input_tokens": 1154,
            "cache_read_input_tokens": 0,
            "output_tokens": 99,
        }
    )
    assert isinstance(answer, Completion)
    assert answer.usage == Usage(
        input_tokens=2500,
        output_tokens=99,
        estimated=False,
        cache_read_tokens=0,
        cache_write_tokens=1154,
    )


@pytest.mark.parametrize(
    "usage",
    [
        {"input_tokens": 31, "output_tokens": 7},
        {"input_tokens": 31, "output_tokens": 7, "cache_read_input_tokens": None,
         "cache_creation_input_tokens": None},
    ],
)  # fmt: skip
def test_absent_or_null_cache_counts_are_zero(usage: dict[str, JsonValue]) -> None:
    answer = _usage_of(usage)
    assert isinstance(answer, Completion)
    assert answer.usage == Usage(input_tokens=31, output_tokens=7, estimated=False)
    assert answer.usage.model_dump(mode="json") == {
        "input_tokens": 31,
        "output_tokens": 7,
        "estimated": False,
    }


@pytest.mark.parametrize(
    ("field", "value"),
    [
        ("cache_read_input_tokens", -1),
        ("cache_read_input_tokens", "1154"),
        ("cache_creation_input_tokens", 1.5),
        ("cache_creation_input_tokens", True),
    ],
)
def test_a_malformed_cache_count_is_a_malformed_response(field: str, value: JsonValue) -> None:
    usage: dict[str, JsonValue] = {"input_tokens": 31, "output_tokens": 7, field: value}
    assert _usage_of(usage) == BackendFailure(reason="malformed_response")


def test_cached_tokens_cannot_exceed_the_input_they_are_part_of() -> None:
    with pytest.raises(ValueError, match="cannot exceed"):
        Usage(input_tokens=10, output_tokens=1, estimated=False, cache_read_tokens=11)


def test_the_gateway_charges_the_total_input() -> None:
    # The budget sees 2 523 + 101 tokens for call 12, not 1 369 + 101 (M12).
    ledger = MemoryLedger()
    now = 1_000_000

    class Clock:
        def now(self) -> int:
            return now

    backend = AnthropicMessagesBackend(
        claude_config(),
        None,
        transport=httpx2.MockTransport(
            Recorder(
                body=_reply(
                    {
                        "input_tokens": 1369,
                        "cache_read_input_tokens": 1154,
                        "cache_creation_input_tokens": 0,
                        "output_tokens": 101,
                    }
                )
            )
        ),
    )
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))

    async def session() -> None:
        try:
            outcome = await gateway.complete(ALICE, golden_request())
            assert isinstance(outcome, Completed)
        finally:
            await gateway.aclose()

    run(session())
    window = ledger.window(ALICE, now, 86_400)
    assert (window.calls, window.tokens) == (1, 2624)


SYSTEM_CACHED = [
    {
        "type": "text",
        "text": "You are Alice.\nYou keep the café.",
        "cache_control": {"type": "ephemeral"},
    }
]


@pytest.mark.parametrize("schema", [True, False])
def test_the_system_prompt_is_one_marked_block_when_cached(schema: bool) -> None:
    # M11: no mark, or a mark on the user message, breaks this body.
    handler = Recorder()
    config = claude_config(
        prompt_cache="system",
        reasoning="off",
        effort="medium",
        structured_output="json_schema" if schema else "none",
    )
    backend = AnthropicMessagesBackend(config, None, transport=httpx2.MockTransport(handler))

    async def session() -> None:
        try:
            await backend.complete(bounded_request())
        finally:
            await backend.aclose()

    run(session())
    body = json.loads(handler.seen[0].content)
    output_config: dict[str, object] = {"effort": "medium"}
    if schema:
        output_config["format"] = {
            "type": "json_schema",
            "schema": {
                "type": "object",
                "properties": {"act": {"enum": ["say", "wait"]}, "words": {"type": "string"}},
                "required": ["act", "words"],
                "additionalProperties": False,
            },
        }
    assert body == {
        "model": "claude-test",
        "max_tokens": 256,
        "messages": [
            {"role": "user", "content": "Bob: one coffee?"},
            {"role": "assistant", "content": "Coming up."},
            {"role": "user", "content": "Thanks."},
        ],
        "system": SYSTEM_CACHED,
        "thinking": {"type": "disabled"},
        "output_config": output_config,
    }


def test_prompt_cache_is_refused_off_the_anthropic_kind(tmp_path: Path) -> None:
    local = 'base_url = "http://127.0.0.1:11434/v1"\nmodel = "m"\n'
    with pytest.raises(ConfigError) as refused:
        load(write_table(tmp_path, local + 'prompt_cache = "system"\n'))
    assert "prompt_cache" in str(refused.value)
    claude = 'kind = "anthropic"\nbase_url = "https://api.anthropic.com"\nmodel = "m"\n'
    table = load(write_table(tmp_path, claude + 'prompt_cache = "system"\n')).backends["x"]
    assert table.prompt_cache == "system"

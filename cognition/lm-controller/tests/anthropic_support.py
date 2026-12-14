"""Shared values for the Messages adapter's tests: a canned answer, a recording mock handler, a Claude table, a
bounded request, one call over httpx2's mock transport, and a configuration file with one backend table."""

from __future__ import annotations

import json
from pathlib import Path

import httpx2
from support import golden_request, run

from mineworld_cognition.backend.anthropic_messages import AnthropicMessagesBackend
from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Message,
    Sampling,
)
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.secrets import Secret


def answer(stop_reason: str = "end_turn", *, usage: bool = True) -> bytes:
    body: dict[str, object] = {
        "type": "message",
        "role": "assistant",
        "content": [
            {"type": "text", "text": '{"act":'},
            {"type": "text", "text": '"say"}'},
        ],
        "stop_reason": stop_reason,
    }
    if usage:
        body["usage"] = {"input_tokens": 31, "output_tokens": 7}
    return json.dumps(body).encode()


def claude_config(**overrides: object) -> BackendConfig:
    fields: dict[str, object] = {
        "kind": "anthropic",
        "base_url": "https://api.example.com",
        "model": "claude-test",
        "key_env": "MWTEST_ANTHROPIC_KEY",
    }
    fields.update(overrides)
    return BackendConfig.model_validate(fields)


class Recorder:
    def __init__(
        self, status: int = 200, body: bytes | None = None, headers: dict[str, str] | None = None
    ) -> None:
        self.status = status
        self.body = answer() if body is None else body
        self.headers = headers or {}
        self.seen: list[httpx2.Request] = []

    def __call__(self, sent: httpx2.Request) -> httpx2.Response:
        self.seen.append(sent)
        return httpx2.Response(self.status, content=self.body, headers=self.headers)


def bounded_request() -> CompletionRequest:
    return CompletionRequest(
        purpose="decide",
        messages=(
            Message(role="system", text="You are Alice."),
            Message(role="system", text="You keep the café."),
            Message(role="user", text="Bob: one coffee?"),
            Message(role="assistant", text="Coming up."),
            Message(role="user", text="Thanks."),
        ),
        output_schema={
            "type": "object",
            "properties": {
                "act": {"enum": ["say", "wait"]},
                "words": {"type": "string", "maxLength": 480},
            },
            "required": ["act", "words"],
        },
        sampling=Sampling(temperature_milli=700, max_output_tokens=256, seed=42),
    )


def ask(
    config: BackendConfig,
    handler: Recorder,
    asked: CompletionRequest | None = None,
    *,
    key: Secret | None = None,
) -> Completion | BackendFailure:
    backend = AnthropicMessagesBackend(config, key, transport=httpx2.MockTransport(handler))

    async def session() -> Completion | BackendFailure:
        try:
            return await backend.complete(asked or golden_request())
        finally:
            await backend.aclose()

    return run(session())


def write_table(tmp_path: Path, backend_table: str) -> Path:
    path = tmp_path / "cognition.toml"
    path.write_text(
        '[recording]\nmode = "replay"\ncassette = "c.jsonl"\n[tiers]\nsocial = "x"\n'
        f"[backends.x]\n{backend_table}",
        encoding="utf-8",
        newline="\n",
    )
    return path

"""The one HTTP adapter: the OpenAI-compatible chat-completions schema over `httpx2` (D-P5-4; DEP-27).

It reaches Ollama, llama.cpp's server, LM Studio, vLLM and any hosted OpenAI-compatible API the operator
configures. Its rules:

(a) it is built only from a `BackendConfig` and an already-resolved key; it reads no environment
    variable at all, and its client is created with `trust_env=False`, so no proxy, `.netrc` or
    certificate variable is read either (F-P5-1);
(b) `base_url` has no default;
(c) no retries: one call is one request and one ledger entry, with one exception: a server that answers 400 or
    501 naming structured output (Ollama: "structured output is unavailable") gets the same call once more
    without `response_format`, and the backend stops sending the schema for the rest of the session; the
    result says `requests=2` and the gateway charges both (operator ruling 2026-11-30, §11.13 item 4);
(d) `Authorization` is sent only when a key was given, and nothing here logs a request or a header;
(e) this is the only module that imports `httpx2`.

A failure never carries a response body, a header or the URL (AP5-9): only a typed reason, a status, and
the integer of a delta-seconds `Retry-After` (pr-s10-p6 F-P6-2).
"""

from __future__ import annotations

import json
import sys
from collections.abc import Mapping
from dataclasses import dataclass

import httpx2
from mineworld_sdk.wire.ids import JsonValue

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Finish,
    Usage,
    estimate_tokens,
    retry_after_seconds,
)
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.secrets import Secret

_FINISH: Mapping[str, Finish] = {
    "stop": "complete",
    "length": "length",
    "content_filter": "refused",
}
_REASONING_EFFORT = {"off": "none", "low": "low", "medium": "medium", "high": "high"}
_SCHEMA_NAME = "answer"


def request_body(config: BackendConfig, request: CompletionRequest) -> dict[str, object]:
    """The JSON body of `POST {base_url}/chat/completions` for one request."""
    body: dict[str, object] = {
        "model": config.model,
        "messages": [
            {"role": message.role, "content": message.text} for message in request.messages
        ],
        config.output_limit: request.sampling.max_output_tokens,
        "stream": False,
    }
    if config.temperature == "send":
        body["temperature"] = request.sampling.temperature_milli / 1000
    if request.sampling.seed is not None:
        body["seed"] = request.sampling.seed
    if request.output_schema is not None:
        if config.structured_output == "json_schema":
            body["response_format"] = {
                "type": "json_schema",
                "json_schema": {
                    "name": _SCHEMA_NAME,
                    "schema": request.output_schema,
                    "strict": True,
                },
            }
        elif config.structured_output == "json_object":
            body["response_format"] = {"type": "json_object"}
    if config.reasoning != "unset":
        body["reasoning_effort"] = _REASONING_EFFORT[config.reasoning]
    return body


def _count(value: JsonValue) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) and value >= 0 else None


def _parse(payload: JsonValue, request: CompletionRequest) -> Completion | BackendFailure:
    malformed = BackendFailure(reason="malformed_response")
    if not isinstance(payload, dict):
        return malformed
    choices = payload.get("choices")
    if not isinstance(choices, list) or not choices or not isinstance(choices[0], dict):
        return malformed
    choice = choices[0]
    message = choice.get("message")
    reason = choice.get("finish_reason")
    if not isinstance(message, dict) or not isinstance(reason, str) or reason not in _FINISH:
        return malformed
    content = message.get("content")
    finish = _FINISH[reason]
    if content is None and finish == "refused":
        content = ""
    if not isinstance(content, str):
        return malformed
    usage = payload.get("usage")
    prompt = _count(usage.get("prompt_tokens")) if isinstance(usage, dict) else None
    completion = _count(usage.get("completion_tokens")) if isinstance(usage, dict) else None
    if prompt is not None and completion is not None:
        counted = Usage(input_tokens=prompt, output_tokens=completion, estimated=False)
    else:
        asked = "".join(sent.text for sent in request.messages)
        counted = Usage(
            input_tokens=estimate_tokens(asked),
            output_tokens=estimate_tokens(content),
            estimated=True,
        )
    return Completion(text=content, finish=finish, usage=counted)


SCHEMA_DROPPED_NOTICE = "[cognition] structured output dropped: the server refused the output schema, so this session asks without it"
"""Printed once per backend when the schema is dropped (red team 565-g6 §2b): an unconstrained session must be
visible, and the live gate fails on it (`correction_memory.rs`)."""
SENT_EVENT = "send_request_body.complete"
"""httpcore's trace event (`http11.` or `http2.` prefixed) once a request's body is written: a request sent."""
SCHEMA_REFUSED_STATUS = frozenset({400, 501})
SCHEMA_WORDS = ("structured output", "response_format", "json_schema")
"""What a refusal must name to count as "this server cannot constrain output" (§11.13 item 4): Ollama answers 501
"structured output is unavailable" for a model build without grammar support."""


@dataclass(frozen=True)
class _SchemaRefused:
    """The server refused the request because of its output schema. Internal to this module: never returned."""

    status: int


def _refuses_the_schema(
    config: BackendConfig, request: CompletionRequest, response: httpx2.Response
) -> bool:
    """A 400 or 501 whose body names structured output, to a request that sent a schema. The body is read only to
    decide this and is never kept or reported (AP5-9)."""
    if request.output_schema is None or config.structured_output != "json_schema":
        return False
    if response.status_code not in SCHEMA_REFUSED_STATUS:
        return False
    body = response.text.casefold()
    return any(word in body for word in SCHEMA_WORDS)


class OpenAICompatibleBackend:
    def __init__(
        self,
        config: BackendConfig,
        key: Secret | None,
        *,
        transport: httpx2.AsyncBaseTransport | None = None,
    ) -> None:
        self._config = config
        self._url = config.base_url.rstrip("/") + "/chat/completions"
        headers = {"Content-Type": "application/json"}
        if key is not None:
            headers["Authorization"] = f"Bearer {key.reveal()}"
        self._client = httpx2.AsyncClient(
            headers=headers,
            timeout=httpx2.Timeout(config.request_timeout_s),
            trust_env=False,
            follow_redirects=False,
            transport=transport,
        )
        self.requests_sent = 0
        """Every request whose body this backend has finished writing to the server, for the gateway's charge of a
        call cut mid-flight (`gateway.requests_begun`; red team 565-g6 §2b; §11.17 (3)). Counted on the HTTP
        transport's `send_request_body.complete` trace event, or, for a transport that emits no trace (httpx2's
        mock), once it answered; a call cut before its body left is not a request sent. Accepted residual (red
        team 565-20261205, LOW): a cancellation delivered on the trace callback's own `await`, after the last byte
        reached the socket but before it is counted, leaves that request uncharged; the window is the trace
        call's, sub-millisecond, and every other path counts (pr-playable-dialogue-memory.md §11.27)."""

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        first = await self._send(request)
        if not isinstance(first, _SchemaRefused):
            return first
        # The server cannot constrain output: once more without the schema, and never send it again this session.
        self._config = self._config.model_copy(update={"structured_output": "none"})
        print(SCHEMA_DROPPED_NOTICE, file=sys.stderr, flush=True)
        second = await self._send(request)
        if isinstance(second, _SchemaRefused):
            second = BackendFailure(reason="http_status", status=second.status)
        return second.model_copy(update={"requests": 2})

    async def _send(
        self, request: CompletionRequest
    ) -> Completion | BackendFailure | _SchemaRefused:
        content = json.dumps(request_body(self._config, request), ensure_ascii=False).encode()
        sent = False

        async def trace(event: str, _: object) -> None:
            nonlocal sent
            if not sent and event.endswith(SENT_EVENT):
                sent = True
                self.requests_sent += 1

        try:
            response = await self._client.post(
                self._url, content=content, extensions={"trace": trace}
            )
        except httpx2.TimeoutException:
            return BackendFailure(reason="timeout")
        except httpx2.TransportError:
            return BackendFailure(reason="unreachable")
        if not sent:
            sent = True
            self.requests_sent += 1
        if _refuses_the_schema(self._config, request, response):
            return _SchemaRefused(status=response.status_code)
        retry_after = retry_after_seconds(response.headers.get("retry-after"))
        if response.status_code in (401, 403):
            return BackendFailure(reason="unauthorized", retry_after_s=retry_after)
        if not 200 <= response.status_code < 300:
            return BackendFailure(
                reason="http_status", status=response.status_code, retry_after_s=retry_after
            )
        try:
            payload: JsonValue = response.json()
        except ValueError:
            return BackendFailure(reason="malformed_response")
        return _parse(payload, request)

    async def aclose(self) -> None:
        await self._client.aclose()

    def __repr__(self) -> str:
        return f"OpenAICompatibleBackend(model={self._config.model!r})"

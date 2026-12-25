"""Claude by API key: the Anthropic Messages API over `httpx2` (DEP-33; pr-s10-p5b §5.1).

Anthropic's OpenAI-compatibility layer ignores `response_format` and `seed`, so Claude has this adapter
of its own. Its rules are the OpenAI-compatible adapter's (D-P5-4):

(a) it is built only from a `BackendConfig` and an already-resolved key; it reads no environment
    variable, and its client is created with `trust_env=False` (F-P5-1);
(b) `base_url` has no default (`https://api.anthropic.com` in the example);
(c) no retries: one call is one request and one ledger entry;
(d) the key travels in `x-api-key`, only when a key was given; there is never an `Authorization` header,
    and nothing here logs a request or a header.

The request's schema is lowered to Anthropic's strict subset on a **copy** (`strict_schema`): the cassette
key, computed by the recorder on the unlowered request, is unchanged. A failure never carries a response
body, a header or the URL: only a typed reason and a status.

Thinking and effort (pr-haiku-backend.md D-H-3): `reasoning = "off"` sends `thinking: {"type": "disabled"}`;
`low`/`medium`/`high` send that `output_config.effort` and leave thinking at the model's adaptive default;
`effort` sends `output_config.effort` on its own, beside `format` when a schema is sent. `unset` sends nothing,
so a table that sets neither gets exactly the body it got before. Both are configuration, never request, so
the cassette key is unchanged.

Prompt caching (D-H-11): `prompt_cache = "system"` sends the hoisted system text as one block marked
`cache_control: {"type": "ephemeral"}` (5 minutes), so a later request that repeats it reads it from the cache.
Anthropic's `usage.input_tokens` counts only the tokens after that mark; `Usage.input_tokens` is the total, the
cache read (`cache_read_input_tokens`) and write (`cache_creation_input_tokens`) added, and those two are kept
beside it. `off` sends the system prompt as a plain string, as before.
"""

from __future__ import annotations

import json
from collections.abc import Mapping

import httpx2
from mineworld_sdk.wire.ids import JsonValue

from mineworld_cognition.backend.model import (
    SENT_EVENT,
    BackendFailure,
    Completion,
    CompletionRequest,
    Finish,
    Usage,
    estimate_tokens,
    retry_after_seconds,
)
from mineworld_cognition.backend.strict_schema import lower_schema
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.secrets import Secret

API_VERSION = "2023-06-01"
_FINISH: Mapping[str, Finish] = {
    "end_turn": "complete",
    "stop_sequence": "complete",
    "max_tokens": "length",
    "refusal": "refused",
}


def request_body(config: BackendConfig, request: CompletionRequest) -> dict[str, object]:
    """The JSON body of `POST {base_url}/v1/messages` for one request."""
    system = [message.text for message in request.messages if message.role == "system"]
    body: dict[str, object] = {
        "model": config.model,
        "max_tokens": request.sampling.max_output_tokens,
        "messages": [
            {"role": message.role, "content": message.text}
            for message in request.messages
            if message.role != "system"
        ],
    }
    if system and config.prompt_cache == "system":
        # One block, marked. The design smoke check measured the read covering the output schema too (D-H-11, N2).
        body["system"] = [
            {"type": "text", "text": "\n".join(system), "cache_control": {"type": "ephemeral"}}
        ]
    elif system:
        body["system"] = "\n".join(system)
    if config.temperature == "send":
        body["temperature"] = request.sampling.temperature_milli / 1000
    output_config: dict[str, object] = {}
    if config.reasoning == "off":
        body["thinking"] = {"type": "disabled"}
    elif config.reasoning != "unset":
        output_config["effort"] = config.reasoning  # thinking stays the model's adaptive default
    if config.effort != "unset":  # the config refuses it beside reasoning low|medium|high
        output_config["effort"] = config.effort
    if request.output_schema is not None and config.structured_output == "json_schema":
        output_config["format"] = {
            "type": "json_schema",
            "schema": lower_schema(request.output_schema),
        }
    if output_config:
        body["output_config"] = output_config
    return body


def _count(value: JsonValue) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) and value >= 0 else None


def _cached(usage: dict[str, JsonValue], field: str) -> int | None:
    """A cache count of the usage report: absent or null is 0 (no cache was used); anything but a non-negative
    integer is None, which makes the answer malformed."""
    value = usage.get(field)
    return 0 if value is None else _count(value)


def _usage(usage: JsonValue, request: CompletionRequest, answer: str) -> Usage | None:
    """The call's usage, with `input_tokens` the total: Anthropic reports only the uncached tail as `input_tokens`,
    and the cache read and write beside it (D-H-11). None when a reported cache count is malformed."""
    given = _count(usage.get("input_tokens")) if isinstance(usage, dict) else None
    produced = _count(usage.get("output_tokens")) if isinstance(usage, dict) else None
    if not isinstance(usage, dict) or given is None or produced is None:
        asked = "".join(sent.text for sent in request.messages)
        return Usage(
            input_tokens=estimate_tokens(asked),
            output_tokens=estimate_tokens(answer),
            estimated=True,
        )
    read = _cached(usage, "cache_read_input_tokens")
    written = _cached(usage, "cache_creation_input_tokens")
    if read is None or written is None:
        return None
    return Usage(
        input_tokens=given + read + written,
        output_tokens=produced,
        estimated=False,
        cache_read_tokens=read,
        cache_write_tokens=written,
    )


def _parse(payload: JsonValue, request: CompletionRequest) -> Completion | BackendFailure:
    malformed = BackendFailure(reason="malformed_response")
    if not isinstance(payload, dict):
        return malformed
    reason = payload.get("stop_reason")
    content = payload.get("content")
    if not isinstance(reason, str) or reason not in _FINISH or not isinstance(content, list):
        return malformed
    texts: list[str] = []
    for block in content:
        if not isinstance(block, dict):
            return malformed
        if block.get("type") == "text":
            text = block.get("text")
            if not isinstance(text, str):
                return malformed
            texts.append(text)
    answer = "".join(texts)
    counted = _usage(payload.get("usage"), request, answer)
    if counted is None:
        return malformed
    return Completion(text=answer, finish=_FINISH[reason], usage=counted)


class AnthropicMessagesBackend:
    def __init__(
        self,
        config: BackendConfig,
        key: Secret | None,
        *,
        transport: httpx2.AsyncBaseTransport | None = None,
    ) -> None:
        self._config = config
        self._url = config.base_url.rstrip("/") + "/v1/messages"
        headers = {"Content-Type": "application/json", "anthropic-version": API_VERSION}
        if key is not None:
            headers["x-api-key"] = key.reveal()
        self._client = httpx2.AsyncClient(
            headers=headers,
            timeout=httpx2.Timeout(config.request_timeout_s),
            trust_env=False,
            follow_redirects=False,
            transport=transport,
        )
        self.requests_sent = 0
        """Every request whose body this backend has finished writing, for the gateway's charge of a call cut
        mid-flight (`gateway.requests_begun`), exactly as the OpenAI-compatible adapter counts (pr-haiku-backend.md
        D-H-5, HB-a C2): on the HTTP transport's `send_request_body.complete` trace event, or, for a transport that
        emits no trace (httpx2's mock), once it answered. A call cut before its body left is not a request sent. The
        same accepted residual (pr-playable-dialogue-memory.md §11.27): a cancellation delivered on the trace
        callback's own `await`, after the last byte left but before it is counted, leaves that request uncharged."""

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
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
            self.requests_sent += 1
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
        return f"AnthropicMessagesBackend(model={self._config.model!r})"

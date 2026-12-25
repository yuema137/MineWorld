"""The provider-neutral interface to a language model (pr-s10-p5-backends.md D-P5-2).

A cognition component asks a question as a `CompletionRequest` and receives a `Completion`, or a
`BackendFailure` when the model could not be asked. Nothing here names a provider, a model, an endpoint,
a tier, a binding or a key (I-10): those belong to the operator's configuration, which selects the
backend before a request is built (D-P5-3). The request is the cassette's key material, so it holds no
float: a temperature is in thousandths (`temperature_milli`, D-P5-6).
"""

from __future__ import annotations

from typing import Annotated, Literal, Protocol

from mineworld_sdk.wire.ids import JsonValue
from pydantic import BaseModel, ConfigDict, Field, model_validator

Purpose = Literal["decide", "summarize"]
"""Why the model is asked: a decision a seat acts on, or a summary memory keeps (step-17 §3.7.1)."""

Role = Literal["system", "user", "assistant"]

Finish = Literal["complete", "length", "refused"]
"""How the model ended: it finished; it hit `max_output_tokens`; it declined (a content filter)."""

FailureReason = Literal[
    "unreachable", "timeout", "queue_timeout", "http_status", "malformed_response", "unauthorized"
]
"""Why no completion exists. A failure is never something the model said, so it is never recorded.
`queue_timeout` is the gateway's own: the call's bound ended while it waited for an in-flight slot, so it never
reached the backend and cost nothing (ARC-57 dated note 2026-11-27)."""

_U32_MAX = 2**32 - 1


class CognitionModel(BaseModel):
    """Strict, frozen, closed: the configuration every model of this package shares (as the SDK's)."""

    model_config = ConfigDict(strict=True, frozen=True, extra="forbid")


class Message(CognitionModel):
    role: Role
    text: str


class Sampling(CognitionModel):
    temperature_milli: Annotated[int, Field(ge=0, le=2000)]
    """The temperature times 1 000: 700 is 0.7. An integer, so the key never formats a float."""
    max_output_tokens: Annotated[int, Field(ge=1, le=32768)]
    seed: Annotated[int, Field(ge=0, le=_U32_MAX)] | None = None


class CompletionRequest(CognitionModel):
    purpose: Purpose
    messages: Annotated[tuple[Message, ...], Field(min_length=1)]
    output_schema: JsonValue | None = None
    """The JSON Schema the answer must satisfy, or None for free text. It may hold no float."""
    sampling: Sampling


def _zero(value: int) -> bool:
    return value == 0


class Usage(CognitionModel):
    input_tokens: Annotated[int, Field(ge=0)]
    """**All** the input the call sent: the part the server read from its prompt cache and the part it wrote to it
    included (pr-haiku-backend.md D-H-11, Q8), so a token ceiling counts the same work whatever the server cached."""
    output_tokens: Annotated[int, Field(ge=0)]
    estimated: bool
    """True when the backend reported no usage and the numbers are the gateway's estimate."""
    cache_read_tokens: Annotated[int, Field(ge=0)] = Field(default=0, exclude_if=_zero)
    """Of `input_tokens`, those the server read from its prompt cache (priced lower). Left out when 0, so an entry
    from a backend that reports no cache serializes as it always did."""
    cache_write_tokens: Annotated[int, Field(ge=0)] = Field(default=0, exclude_if=_zero)
    """Of `input_tokens`, those the server wrote to its prompt cache (priced higher). Left out when 0."""

    @model_validator(mode="after")
    def _cached_within_input(self) -> Usage:
        if self.cache_read_tokens + self.cache_write_tokens > self.input_tokens:
            raise ValueError("cached tokens are part of input_tokens, so they cannot exceed it")
        return self


def _one_request(value: int) -> bool:
    return value == 1


class Completion(CognitionModel):
    text: str
    finish: Finish
    usage: Usage
    requests: Annotated[int, Field(ge=1, le=2)] = Field(default=1, exclude_if=_one_request)
    """How many requests the backend sent for this one call: 2 only when a server refused the output schema and
    the call was sent once more without it (§11.13 item 4); the gateway charges each. Left out when 1."""


class BackendFailure(CognitionModel):
    """The model could not be asked. It carries a typed reason and, for `http_status`, the code; never a
    response body, a header or a URL, any of which can carry a key (I-16, AP5-9)."""

    reason: FailureReason
    status: Annotated[int, Field(ge=100, le=599)] | None = None
    retry_after_s: Annotated[int, Field(ge=0, le=3600)] | None = None
    """The server's `Retry-After` in whole seconds, when it sent one as delta-seconds (pr-s10-p6 F-P6-2).
    Only the integer reaches this type; an HTTP date, or no header, leaves it unset."""
    requests: Annotated[int, Field(ge=1, le=2)] = Field(default=1, exclude_if=_one_request)
    """As `Completion.requests`: 2 when the call without the schema failed too."""

    @model_validator(mode="after")
    def _status_with_http_status_only(self) -> BackendFailure:
        if (self.reason == "http_status") != (self.status is not None):
            raise ValueError("a status code is given exactly when the reason is http_status")
        return self


SENT_EVENT = "send_request_body.complete"
"""The HTTP client's trace event (`http11.` or `http2.` prefixed) once a request's body is written: a request sent.
Both HTTP adapters count `requests_sent` on it (`gateway.requests_begun`); kept here so neither adapter imports the
other (pr-haiku-backend.md HB-a C2)."""

RETRY_AFTER_CAP_S = 3600
"""The longest `Retry-After` the controller will honour (pr-s10-p6 §5.5.2; ARC-57 dated note)."""


def retry_after_seconds(header: str | None) -> int | None:
    """A `Retry-After` header made only of digits, as whole seconds capped at `RETRY_AFTER_CAP_S`.

    Anything else (an HTTP date, an empty value, no header) gives `None`: the controller then uses its own
    backoff. The header's text is never kept (I-16)."""
    if header is None or not header.isascii() or not header.isdigit():
        return None
    return min(int(header), RETRY_AFTER_CAP_S)


def estimate_tokens(text: str) -> int:
    """A deterministic token estimate: a quarter of the UTF-8 bytes, rounded up (D-P5-8). Used when a
    backend reports no usage, and by the budget's pre-check."""
    return -(-len(text.encode("utf-8")) // 4)


class ModelBackend(Protocol):
    """Anything that answers a `CompletionRequest`: a scripted function, a cassette, or an adapter."""

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        """Ask once. No retry: one call is one ledger entry (D-P5-4 (c))."""
        ...

    async def aclose(self) -> None:
        """Release what the backend holds (a connection pool; a cassette being written)."""
        ...

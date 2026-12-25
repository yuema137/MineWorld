"""HB-a C2: the Messages adapter counts the requests it sent, so the gateway charges a cut call as the OpenAI-compatible
adapter's (pr-haiku-backend.md D-H-5; F-5): 0 when the call was cut before its body left, 1 once it had.

No socket is opened: httpx2's mock transport (which emits no trace) and small transports that trace like httpcore.
"""

from __future__ import annotations

import asyncio
import json

import httpx2
from anthropic_support import Recorder, answer, claude_config
from mineworld_sdk.wire.ids import EntityKey
from support import golden_request, run

from mineworld_cognition.backend.anthropic_messages import AnthropicMessagesBackend
from mineworld_cognition.backend.model import BackendFailure, Completion
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.gateway import Budget, ModelGateway

SEAT = EntityKey("alice")
NOW = 1_000_000


class Clock:
    def now(self) -> int:
        return NOW


def _calls(backend: AnthropicMessagesBackend, times: int) -> list[int]:
    async def session() -> list[int]:
        seen: list[int] = []
        try:
            for _ in range(times):
                outcome = await backend.complete(golden_request())
                assert isinstance(outcome, Completion)
                seen.append(backend.requests_sent)
        finally:
            await backend.aclose()
        return seen

    return run(session())


def test_an_answered_call_is_one_request_sent_without_a_trace() -> None:
    # httpx2's mock emits no trace: the answer itself is the evidence (M4: the answered path not counted).
    backend = AnthropicMessagesBackend(
        claude_config(), None, transport=httpx2.MockTransport(Recorder())
    )
    assert backend.requests_sent == 0
    assert _calls(backend, 2) == [1, 2]


class TracingTransport(httpx2.AsyncBaseTransport):
    """Traces like httpcore, with the body-written event twice (a defensive case: the once-guard must hold)."""

    async def handle_async_request(self, request: httpx2.Request) -> httpx2.Response:
        trace = request.extensions.get("trace")
        assert trace is not None
        for event in (
            "http11.send_request_headers.complete",
            "http11.send_request_body.started",
            "http11.send_request_body.complete",
            "http11.send_request_body.complete",
            "http11.receive_response_headers.complete",
        ):
            await trace(event, {})
        return httpx2.Response(200, content=answer())


def test_a_traced_request_is_counted_once_at_its_body() -> None:
    backend = AnthropicMessagesBackend(claude_config(), None, transport=TracingTransport())
    assert _calls(backend, 2) == [1, 2]


class RaisingTransport(httpx2.AsyncBaseTransport):
    """Fails before any body is written: a connect that times out or is refused."""

    def __init__(self, error: Exception) -> None:
        self.error = error

    async def handle_async_request(self, request: httpx2.Request) -> httpx2.Response:
        raise self.error


def test_a_call_that_fails_before_sending_is_no_request_sent() -> None:
    for error, failure in (
        (httpx2.ConnectTimeout("connect timed out"), BackendFailure(reason="timeout")),
        (httpx2.ConnectError("connection refused"), BackendFailure(reason="unreachable")),
    ):
        backend = AnthropicMessagesBackend(claude_config(), None, transport=RaisingTransport(error))

        async def session(
            backend: AnthropicMessagesBackend = backend,
        ) -> BackendFailure | Completion:
            try:
                return await backend.complete(golden_request())
            finally:
                await backend.aclose()

        assert run(session()) == failure
        assert backend.requests_sent == 0


class GatedTransport(httpx2.AsyncBaseTransport):
    """Writes the body only once `opened` is set, tracing `send_request_body.complete` as httpcore does, then holds
    the answer back, so a test can cut the call before or after its request left."""

    def __init__(self) -> None:
        self.opened = asyncio.Event()
        self.written = asyncio.Event()

    async def handle_async_request(self, request: httpx2.Request) -> httpx2.Response:
        await self.opened.wait()
        trace = request.extensions.get("trace")
        if trace is not None:
            await trace("http11.send_request_body.complete", {})
        self.written.set()
        await asyncio.sleep(60)
        return httpx2.Response(200, content=json.dumps({}).encode())


def _charged_when_cut(after_written: bool) -> int:
    transport = GatedTransport()
    backend = AnthropicMessagesBackend(claude_config(), None, transport=transport)
    ledger = MemoryLedger()
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))

    async def session() -> None:
        call = asyncio.ensure_future(gateway.complete(SEAT, golden_request()))
        await asyncio.sleep(0.05)
        if after_written:
            transport.opened.set()
            await transport.written.wait()
        call.cancel()
        try:
            await call
        except asyncio.CancelledError:
            pass
        await backend.aclose()

    run(session())
    return ledger.window(SEAT, NOW + 1, 3600).calls


def test_the_gateway_charges_a_cut_call_by_the_requests_it_sent() -> None:
    # Before HB-a this adapter kept no count, so `gateway._cut` charged both cases 1.
    assert _charged_when_cut(after_written=False) == 0
    assert _charged_when_cut(after_written=True) == 1

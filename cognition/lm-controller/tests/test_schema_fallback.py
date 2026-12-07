"""Grammar-constrained output and its clean degrade (operator ruling 2026-11-30, `pr-playable-dialogue-memory.md`
§11.13 item 4): a server that refuses the output schema (400 or 501 naming structured output) gets the same call once
more without it, the backend sends no schema for the rest of the session, and the gateway charges both requests.

Also: the controller's own schema (`choice_schema`) closes the act set, so an answer such as `"act": "try"` (the
fifth gate's turn 7) is not expressible under it, and is refused by `parse_choice` where no schema was enforced.
"""

from __future__ import annotations

import asyncio
import json

import httpx2
import pytest
from mineworld_sdk.wire.ids import EntityKey, JsonValue
from support import golden_request, run

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest, Usage
from mineworld_cognition.backend.openai_compatible import (
    SCHEMA_DROPPED_NOTICE,
    OpenAICompatibleBackend,
)
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import (
    ContentFailure,
    SocialChoice,
    choice_schema,
    parse_choice,
)
from mineworld_cognition.gateway import Budget, Completed, Failed, ModelGateway

ANSWER = {
    "choices": [
        {"message": {"role": "assistant", "content": '{"act":"say"}'}, "finish_reason": "stop"}
    ],
    "usage": {"prompt_tokens": 31, "completion_tokens": 7},
}
OLLAMA_REFUSAL = (
    501,
    b'{"error":{"message":"structured output is unavailable","type":"api_error"}}',
)
SEAT = EntityKey("alice")


class Clock:
    def now(self) -> int:
        return 1_760_000_000


class Server:
    """A mock-transport handler answering each request with the next canned (status, body); keeps every request."""

    def __init__(self, *answers: tuple[int, bytes]) -> None:
        self.answers = list(answers)
        self.seen: list[dict[str, object]] = []

    def __call__(self, sent: httpx2.Request) -> httpx2.Response:
        self.seen.append(json.loads(sent.content))
        status, body = self.answers.pop(0) if len(self.answers) > 1 else self.answers[0]
        return httpx2.Response(status, content=body)


def _ok() -> tuple[int, bytes]:
    return 200, json.dumps(ANSWER).encode()


def _backend(server: Server, structured_output: str = "json_schema") -> OpenAICompatibleBackend:
    config = BackendConfig.model_validate(
        {
            "kind": "openai-compatible",
            "base_url": "http://127.0.0.1:9/v1",
            "model": "test-model",
            "structured_output": structured_output,
        }
    )
    return OpenAICompatibleBackend(config, None, transport=httpx2.MockTransport(server))


def _calls(
    backend: OpenAICompatibleBackend, n: int
) -> tuple[list[Completed | Failed], MemoryLedger]:
    ledger = MemoryLedger()
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))

    async def session() -> list[Completed | Failed]:
        try:
            outcomes: list[Completed | Failed] = []
            for _ in range(n):
                outcome = await gateway.complete(SEAT, golden_request())
                assert isinstance(outcome, Completed | Failed), outcome
                outcomes.append(outcome)
            return outcomes
        finally:
            await backend.aclose()

    return run(session()), ledger


def test_a_refused_schema_is_sent_once_more_without_it_charged_twice_then_never_sent_again() -> (
    None
):
    server = Server(OLLAMA_REFUSAL, _ok())
    outcomes, ledger = _calls(_backend(server), 3)
    assert all(isinstance(outcome, Completed) for outcome in outcomes)
    assert "response_format" in server.seen[0]
    assert all("response_format" not in body for body in server.seen[1:]), (
        "never again this session"
    )
    assert len(server.seen) == 4, "the refused request, its repeat, then one request per call"
    assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 4, "every request is charged"


def test_a_400_naming_response_format_degrades_the_same_way() -> None:
    server = Server(
        (400, b'{"error":{"message":"response_format json_schema is not supported"}}'), _ok()
    )
    outcomes, ledger = _calls(_backend(server), 1)
    assert isinstance(outcomes[0], Completed)
    assert outcomes[0].completion.requests == 2
    assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 2


def test_another_error_is_not_mistaken_for_a_schema_refusal() -> None:
    for status, body in (
        (400, b'{"error":"model not found"}'),
        (501, b'{"error":"not implemented"}'),
    ):
        server = Server((status, body))
        outcomes, ledger = _calls(_backend(server), 1)
        failed = outcomes[0]
        assert isinstance(failed, Failed) and failed.failure.status == status
        assert failed.failure.requests == 1 and len(server.seen) == 1
        assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 1


def test_a_repeat_that_fails_too_is_one_failure_charged_twice() -> None:
    server = Server(OLLAMA_REFUSAL, (500, b"{}"))
    outcomes, ledger = _calls(_backend(server), 1)
    failed = outcomes[0]
    assert isinstance(failed, Failed) and failed.failure == BackendFailure(
        reason="http_status", status=500, requests=2
    )
    assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 2


def test_a_backend_configured_without_a_schema_never_sends_one_and_never_repeats() -> None:
    server = Server(OLLAMA_REFUSAL)
    outcomes, _ = _calls(_backend(server, structured_output="none"), 1)
    assert "response_format" not in server.seen[0]
    assert isinstance(outcomes[0], Failed) and len(server.seen) == 1


def test_the_controller_schema_closes_the_act_set_and_try_is_refused_without_it() -> None:
    for go, amount, sleep in ((False, False, False), (True, True, True)):
        schema = choice_schema(go=go, amount=amount, sleep=sleep)
        properties = schema["properties"]
        assert isinstance(properties, dict)
        act = properties["act"]
        assert isinstance(act, dict)
        acts = act["enum"]
        assert isinstance(acts, list)
        assert "try" not in acts and {"say", "attempt", "nothing"} <= set(acts)
        assert schema["additionalProperties"] is False
        assert schema["required"] == list(properties), "every key is required"
        for each in acts:
            assert isinstance(each, str)
            answer: dict[str, JsonValue] = {key: None for key in properties}
            answer |= {"act": each, "words": "", "recalls": []}
            parsed = parse_choice(
                Completion(
                    text=json.dumps(answer),
                    finish="complete",
                    usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
                )
            )
            assert isinstance(parsed, SocialChoice), (each, parsed)
    fifth_gate = (
        '{"act": "try", "to": null, "words": "", "offer": 1, "recalls": [{"quote": "The correction\'s in my'
        ' register already. Pharmacy it is."}]}'
    )
    refused = parse_choice(
        Completion(
            text=fifth_gate,
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )
    assert isinstance(refused, ContentFailure) and refused.reason == "schema"


class SlowRepeat:
    """A loopback server on real sockets (so the HTTP transport traces when a request's body is written): it
    refuses the schema at once, then reads the repeat whole and holds it far past any bound."""

    def __init__(self) -> None:
        self.seen = 0
        self.port = 0
        self._held: list[asyncio.StreamWriter] = []
        self._server: asyncio.Server | None = None

    async def start(self) -> None:
        self._server = await asyncio.start_server(self._serve, "127.0.0.1", 0)
        self.port = self._server.sockets[0].getsockname()[1]

    async def _serve(self, reader: asyncio.StreamReader, writer: asyncio.StreamWriter) -> None:
        while True:
            try:
                head = await reader.readuntil(b"\r\n\r\n")
            except (asyncio.IncompleteReadError, ConnectionError):
                return
            length = next(
                int(line.split(b":")[1])
                for line in head.split(b"\r\n")
                if line.lower().startswith(b"content-length:")
            )
            await reader.readexactly(length)
            self.seen += 1
            if self.seen > 1:
                self._held.append(writer)
                await asyncio.sleep(60)
                return
            status, body = OLLAMA_REFUSAL
            writer.write(
                f"HTTP/1.1 {status} Not Implemented\r\nContent-Type: application/json\r\n"
                f"Content-Length: {len(body)}\r\n\r\n".encode()
                + body
            )
            await writer.drain()

    async def stop(self) -> None:
        for writer in self._held:
            writer.close()
        if self._server is not None:
            self._server.close()


def _slow_backend(server: SlowRepeat) -> OpenAICompatibleBackend:
    config = BackendConfig.model_validate(
        {
            "kind": "openai-compatible",
            "base_url": f"http://127.0.0.1:{server.port}/v1",
            "model": "test-model",
            "structured_output": "json_schema",
        }
    )
    return OpenAICompatibleBackend(config, None)


def test_a_repeat_cut_by_the_bound_is_charged_as_two() -> None:
    """Red team 565-g6 §2b: two requests were sent, so two are charged, even though the call ended in a timeout."""
    server = SlowRepeat()
    ledger = MemoryLedger()

    async def session() -> Completed | Failed:
        await server.start()
        backend = _slow_backend(server)
        gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))
        try:
            outcome = await gateway.complete(SEAT, golden_request(), timeout_s=1.0)
            assert isinstance(outcome, Completed | Failed)
            return outcome
        finally:
            await backend.aclose()
            await server.stop()

    outcome = run(session())
    assert isinstance(outcome, Failed) and outcome.failure.reason == "timeout"
    assert server.seen == 2
    assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 2


def test_a_repeat_cut_by_a_stop_is_charged_as_two() -> None:
    server = SlowRepeat()
    ledger = MemoryLedger()

    async def session() -> None:
        await server.start()
        backend = _slow_backend(server)
        gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))
        call = asyncio.ensure_future(gateway.complete(SEAT, golden_request()))
        while server.seen < 2:
            await asyncio.sleep(0.01)
        call.cancel()
        try:
            await call
        except asyncio.CancelledError:
            pass
        await backend.aclose()
        await server.stop()

    run(session())
    assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 2


def test_dropping_the_schema_is_announced_once(capsys: pytest.CaptureFixture[str]) -> None:
    server = Server(OLLAMA_REFUSAL, _ok())
    _calls(_backend(server), 3)
    assert capsys.readouterr().err.count(SCHEMA_DROPPED_NOTICE) == 1


class Preparing:
    """A backend that counts the requests it sends (`requests_sent`) and prepares for a while before each one: a
    call cancelled while it prepares has sent nothing; one cancelled after it sent is in flight."""

    def __init__(self) -> None:
        self.requests_sent = 0
        self.sent = asyncio.Event()

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        await asyncio.sleep(0.2)
        self.requests_sent += 1
        self.sent.set()
        await asyncio.sleep(60)
        return Completion(
            text="{}",
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )

    async def aclose(self) -> None:
        return None


def _cancelled(after_send: bool) -> int:
    backend = Preparing()
    ledger = MemoryLedger()
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))

    async def session() -> None:
        call = asyncio.ensure_future(gateway.complete(SEAT, golden_request()))
        if after_send:
            await backend.sent.wait()
        else:
            await asyncio.sleep(0.05)
        call.cancel()
        try:
            await call
        except asyncio.CancelledError:
            pass

    run(session())
    return ledger.window(SEAT, Clock().now() + 1, 3600).calls


def test_a_consult_cancelled_before_its_request_left_is_not_charged_one_in_flight_is() -> None:
    """§11.17: a preempted consult whose request was never sent costs nothing; a request already in flight when
    the consult is cancelled is charged, as before (the sixth gate's two preempted consults reached the model:
    Ollama logged both, answered 500 when the client closed)."""
    assert _cancelled(after_send=False) == 0
    assert _cancelled(after_send=True) == 1


class GatedTransport(httpx2.AsyncBaseTransport):
    """A transport that, like httpcore, traces `send_request_body.complete` once a request's body is written; here
    the write waits for `opened`, so a test can cut a call before or after its request left."""

    def __init__(self, *, hold_s: float = 60.0) -> None:
        self.opened = asyncio.Event()
        self.written = asyncio.Event()
        self.hold_s = hold_s

    async def handle_async_request(self, request: httpx2.Request) -> httpx2.Response:
        await self.opened.wait()
        trace = request.extensions.get("trace")
        if trace is not None:
            await trace("http11.send_request_body.complete", {})
        self.written.set()
        await asyncio.sleep(self.hold_s)
        return httpx2.Response(200, content=json.dumps(ANSWER).encode())


def test_an_answered_request_is_counted_once_traced_or_not() -> None:
    """Red team 565-20261205 (LOW): `requests_sent` counts each answered request exactly once, whether the
    transport traced the write (counted there, not again on the answer) or emitted no trace (httpx2's mock:
    counted on the answer, the fallback)."""
    traced = GatedTransport(hold_s=0)
    traced.opened.set()
    config = BackendConfig.model_validate(
        {"kind": "openai-compatible", "base_url": "http://127.0.0.1:9/v1", "model": "test-model"}
    )

    async def answered(backend: OpenAICompatibleBackend, calls: int) -> int:
        try:
            for _ in range(calls):
                assert isinstance(await backend.complete(golden_request()), Completion)
            return backend.requests_sent
        finally:
            await backend.aclose()

    assert run(answered(OpenAICompatibleBackend(config, None, transport=traced), 2)) == 2
    mock = Server(_ok())
    assert run(answered(_backend(mock, structured_output="none"), 3)) == 3


REQUEST_EVENTS = (
    # httpcore2 2.13.1's stream for one request on a fresh connection whose first connect attempt failed and was
    # retried after its back-off (`connection.retry.*`, connection.py). One addition is NOT observed behaviour:
    # httpcore2 completes each trace context once, so `send_request_body.complete` comes once per request; the second
    # one below is a defensive case for other transports, and it is what pins the once-guard.
    "connection.connect_tcp.started",
    "connection.connect_tcp.failed",
    "connection.retry.started",
    "connection.retry.complete",
    "connection.connect_tcp.started",
    "connection.connect_tcp.complete",
    "http11.send_request_headers.started",
    "http11.send_request_headers.complete",
    "http11.send_request_body.started",
    "http11.send_request_body.complete",
    "http11.send_request_body.complete",
    "http11.receive_response_headers.started",
    "http11.receive_response_headers.complete",
    "http11.receive_response_body.started",
    "http11.receive_response_body.complete",
    "http11.response_closed.started",
    "http11.response_closed.complete",
)


class ReplayingTransport(httpx2.AsyncBaseTransport):
    """Replays `REQUEST_EVENTS` on the request's trace callback, then answers."""

    async def handle_async_request(self, request: httpx2.Request) -> httpx2.Response:
        trace = request.extensions.get("trace")
        if trace is not None:
            for event in REQUEST_EVENTS:
                await trace(event, {})
        return httpx2.Response(200, content=json.dumps(ANSWER).encode())


def test_a_realistic_trace_stream_counts_each_request_once() -> None:
    """Coordinator mutant on #718 (survived): counting every `.started` event over-charges on a real stream (several
    events per request, a connection retry). The repeated body-written event is defensive, not httpcore2's behaviour
    (see `REQUEST_EVENTS`); it is what catches a missing once-guard. Each request is one request sent, however many
    events it traces."""
    config = BackendConfig.model_validate(
        {"kind": "openai-compatible", "base_url": "http://127.0.0.1:9/v1", "model": "test-model"}
    )
    backend = OpenAICompatibleBackend(config, None, transport=ReplayingTransport())

    async def counts() -> list[int]:
        seen: list[int] = []
        try:
            for _ in range(2):
                assert isinstance(await backend.complete(golden_request()), Completion)
                seen.append(backend.requests_sent)
        finally:
            await backend.aclose()
        return seen

    assert run(counts()) == [1, 2]


class SteppedTransport(httpx2.AsyncBaseTransport):
    """Replays a given trace stream and records `requests_sent` after each event, then answers, fails mid-request
    (`httpx2.WriteError`, as httpcore2 raises when a body write fails), or hangs until cancelled."""

    def __init__(self, events: tuple[str, ...], end: str) -> None:
        self.events = events
        self.end = end
        self.backend: OpenAICompatibleBackend | None = None
        self.counts: list[tuple[str, int]] = []
        self.reached = asyncio.Event()

    async def handle_async_request(self, request: httpx2.Request) -> httpx2.Response:
        trace = request.extensions.get("trace")
        assert trace is not None and self.backend is not None
        for event in self.events:
            await trace(event, {})
            self.counts.append((event, self.backend.requests_sent))
        self.reached.set()
        if self.end == "fail":
            raise httpx2.WriteError("the body write failed")
        if self.end == "hang":
            await asyncio.sleep(60)
        return httpx2.Response(200, content=json.dumps(ANSWER).encode())


def _stepped(events: tuple[str, ...], end: str) -> tuple[SteppedTransport, OpenAICompatibleBackend]:
    transport = SteppedTransport(events, end)
    config = BackendConfig.model_validate(
        {"kind": "openai-compatible", "base_url": "http://127.0.0.1:9/v1", "model": "test-model"}
    )
    backend = OpenAICompatibleBackend(config, None, transport=transport)
    transport.backend = backend
    return transport, backend


BEFORE_THE_BODY = (
    "connection.connect_tcp.started",
    "connection.connect_tcp.complete",
    "http11.send_request_headers.started",
    "http11.send_request_headers.complete",
    "http11.send_request_body.started",
)


def test_a_request_whose_body_never_completes_is_not_sent_however_much_else_completed() -> None:
    """Coordinator mutant on #745 (survived): counting on any `.complete` event charges a request whose connection
    and headers completed but whose body never left. The rule is "a call cut before its body left is not a request
    sent": a body write that fails, or a call cancelled mid-body, leaves `requests_sent` at 0."""
    failed, backend = _stepped((*BEFORE_THE_BODY, "http11.send_request_body.failed"), "fail")

    async def fails() -> int:
        try:
            outcome = await backend.complete(golden_request())
            assert isinstance(outcome, BackendFailure) and outcome.reason == "unreachable"
            return backend.requests_sent
        finally:
            await backend.aclose()

    assert run(fails()) == 0
    assert all(count == 0 for _, count in failed.counts), failed.counts

    hanging, backend = _stepped(BEFORE_THE_BODY, "hang")

    async def cancelled() -> int:
        call = asyncio.ensure_future(backend.complete(golden_request()))
        await hanging.reached.wait()
        call.cancel()
        try:
            await call
        except asyncio.CancelledError:
            pass
        await backend.aclose()
        return backend.requests_sent

    assert run(cancelled()) == 0


def test_a_connection_retried_after_a_completed_connect_counts_once_and_only_at_the_body() -> None:
    """A connect that completed, then a connection that failed and was retried (httpcore2's `connection.retry.*`):
    nothing counts until the body is written, and then exactly once."""
    events = (
        "connection.connect_tcp.started",
        "connection.connect_tcp.complete",
        "connection.start_tls.started",
        "connection.start_tls.failed",
        "connection.retry.started",
        "connection.retry.complete",
        "connection.connect_tcp.started",
        "connection.connect_tcp.complete",
        "http11.send_request_headers.started",
        "http11.send_request_headers.complete",
        "http11.send_request_body.started",
        "http11.send_request_body.complete",
        "http11.receive_response_headers.started",
        "http11.receive_response_headers.complete",
    )
    transport, backend = _stepped(events, "answer")

    async def answered() -> int:
        try:
            assert isinstance(await backend.complete(golden_request()), Completion)
            return backend.requests_sent
        finally:
            await backend.aclose()

    assert run(answered()) == 1
    body = events.index("http11.send_request_body.complete")
    assert [count for _, count in transport.counts] == [0] * body + [1] * (len(events) - body), (
        transport.counts
    )


def _cut_through_the_adapter(after_written: bool) -> int:
    transport = GatedTransport()
    config = BackendConfig.model_validate(
        {"kind": "openai-compatible", "base_url": "http://127.0.0.1:9/v1", "model": "test-model"}
    )
    backend = OpenAICompatibleBackend(config, None, transport=transport)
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
    return ledger.window(SEAT, Clock().now() + 1, 3600).calls


def test_the_adapter_counts_a_request_once_its_body_is_written() -> None:
    """#565 CI: a consult preempted while its request was still being handed to the connection was charged though
    the model never saw it (2 charged, 1 request). The HTTP adapter now counts a request on the transport's
    `send_request_body.complete` trace, so a call cut before that costs nothing and one cut after costs one."""
    assert _cut_through_the_adapter(after_written=False) == 0
    assert _cut_through_the_adapter(after_written=True) == 1

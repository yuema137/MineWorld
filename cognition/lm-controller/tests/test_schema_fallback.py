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
    """Refuses the schema at once, then holds the repeat far past any bound."""

    def __init__(self) -> None:
        self.seen = 0

    async def __call__(self, sent: httpx2.Request) -> httpx2.Response:
        self.seen += 1
        if self.seen == 1:
            return httpx2.Response(OLLAMA_REFUSAL[0], content=OLLAMA_REFUSAL[1])
        await asyncio.sleep(60)
        return httpx2.Response(200, content=json.dumps(ANSWER).encode())


def _slow_backend(server: SlowRepeat) -> OpenAICompatibleBackend:
    config = BackendConfig.model_validate(
        {
            "kind": "openai-compatible",
            "base_url": "http://127.0.0.1:9/v1",
            "model": "test-model",
            "structured_output": "json_schema",
        }
    )
    return OpenAICompatibleBackend(config, None, transport=httpx2.MockTransport(server))


def test_a_repeat_cut_by_the_bound_is_charged_as_two() -> None:
    """Red team 565-g6 §2b: two requests were sent, so two are charged, even though the call ended in a timeout."""
    server = SlowRepeat()
    backend = _slow_backend(server)
    ledger = MemoryLedger()
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))

    async def session() -> Completed | Failed:
        try:
            outcome = await gateway.complete(SEAT, golden_request(), timeout_s=0.5)
            assert isinstance(outcome, Completed | Failed)
            return outcome
        finally:
            await backend.aclose()

    outcome = run(session())
    assert isinstance(outcome, Failed) and outcome.failure.reason == "timeout"
    assert server.seen == 2
    assert ledger.window(SEAT, Clock().now() + 1, 3600).calls == 2


def test_a_repeat_cut_by_a_stop_is_charged_as_two() -> None:
    server = SlowRepeat()
    backend = _slow_backend(server)
    ledger = MemoryLedger()
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), ledger, Clock()))

    async def session() -> None:
        call = asyncio.ensure_future(gateway.complete(SEAT, golden_request()))
        while server.seen < 2:
            await asyncio.sleep(0.01)
        call.cancel()
        try:
            await call
        except asyncio.CancelledError:
            pass
        await backend.aclose()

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

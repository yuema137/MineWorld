"""The layered consult engine over scripted answers (pr-s10-p6 §§5.5.3, 5.6, C9; AP6-2, AP6-4, M-P6-2, M-P6-3, M-P6-5).

Every outcome has a test. The clock and the sleep are fakes: a sleep advances the fake clock, and nothing waits.
The 1 000-consult run uses the seeded garbage generator with 30 % garbage and no transport failures, and asserts the
fallback share bound (AP6-4): the expected share is 0.3 cubed, 2.7 %, so the bound of 5 % has room.
"""

from __future__ import annotations

from collections.abc import Awaitable, Callable
from dataclasses import replace

from garbage import as_gate, garbage_script
from memory_fixtures import ALICE, BOB
from mineworld_sdk.errors import MineWorldError
from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import Accepted, ActionRequest, Observation, Rejected
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, EntityKey, EventId
from support import run

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Finish,
    Usage,
)
from mineworld_cognition.budget import BudgetRefusal
from mineworld_cognition.config import BUNDLED_RETRY
from mineworld_cognition.controller.breaker import BreakerOutcome
from mineworld_cognition.controller.consult import (
    ConsultDeps,
    ConsultInput,
    ConsultLimits,
    ConsultRecord,
    LayerPolicies,
    NewestState,
    breaker_outcome,
    consult,
)
from mineworld_cognition.controller.deadline import EXPIRED, Expired, Expiry
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.retry import BoundRetry, RetryRegistry
from mineworld_cognition.controller.situation import Offer, Person, Situation
from mineworld_cognition.gateway import Failed, GateOutcome, Refused
from mineworld_cognition.memory.retrieve import MemorySection

ANSWER_NOTHING = '{"act": "nothing", "to": null, "words": "", "offer": null, "recalls": []}'
ANSWER_SAY = '{"act": "say", "to": "Bob", "words": "hello", "offer": null, "recalls": []}'

Ask = Callable[[CompletionRequest, float], Awaitable[GateOutcome]]
Submit = Callable[[ActionRequest], Awaitable[Answered | RefusedRequest | Expired]]


class FakeClock:
    """Monotonic fake time: `sleep` advances it and records each sleep, so no test waits."""

    def __init__(self) -> None:
        self.now = 0.0
        self.sleeps: list[float] = []

    def clock(self) -> float:
        return self.now

    async def sleep(self, seconds: float) -> None:
        self.sleeps.append(seconds)
        self.now += seconds


def _bound(layer: str, bundled: str) -> BoundRetry:
    default = BUNDLED_RETRY[layer]  # type: ignore[index]
    return RetryRegistry.installed().bind(default.policy, dict(default.parameters), bundled)


def _policies() -> LayerPolicies:
    return LayerPolicies(
        transport=_bound("transport", "transport"),
        content=_bound("content", "content"),
        semantic=_bound("semantic", "semantic"),
    )


def _situation() -> Situation:
    return Situation(
        me="Alice",
        place="Cafe",
        at=4112,
        present=(Person(label="Bob", entity=BOB),),
        talk_to=("Bob",),
        offers=(Offer(number=1, action_type=ActionTypeId("order"), target_label=None, position=2),),
    )


def _observation() -> Observation:
    talk = {
        "action_type": "talk",
        "target": BOB,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        },
    }
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": 4112,
            "self_location": None,
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": [talk],
        }
    )


def _input(event: str = "1907") -> ConsultInput:
    return ConsultInput(
        seat=EntityKey("alice"),
        persona=Persona(),
        situation=_situation(),
        memory=MemorySection(lines=()),
        trigger=Trigger(event=EventId(event), kind="spoken_to", speaker=BOB, words="hello"),
    )


def _accepted() -> Answered:
    return Answered(
        action_id=ActionId("1"), result=Accepted.model_validate({"accepted": {"events": []}})
    )


def _rejected() -> Answered:
    return Answered(action_id=ActionId("1"), result=Rejected.model_validate({"rejected": "busy"}))


def _completion(text: str) -> Completion:
    finish: Finish = "complete"
    return Completion(
        text=text, finish=finish, usage=Usage(input_tokens=1, output_tokens=1, estimated=False)
    )


def _answer_ask(answer: str | BackendFailure, seen: list[CompletionRequest] | None = None) -> Ask:
    async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
        if seen is not None:
            seen.append(request)
        if isinstance(answer, BackendFailure):
            return Failed(answer)
        return as_gate(_completion(answer))

    return ask


def _accepting(log: list[ActionRequest] | None = None) -> Submit:
    async def submit(request: ActionRequest) -> Answered | RefusedRequest:
        if log is not None:
            log.append(request)
        return _accepted()

    return submit


def _deps(
    clock: FakeClock,
    ask: Ask,
    *,
    submit: Submit | None = None,
    limits: ConsultLimits | None = None,
    current: bool = True,
) -> ConsultDeps:
    state = NewestState(situation=_situation(), observation=_observation())
    return ConsultDeps(
        ask=ask,
        newest=lambda: state,
        current=lambda: current,
        submit=submit or _accepting(),
        clock=clock.clock,
        sleep=clock.sleep,
        policies=_policies(),
        limits=limits or ConsultLimits(expiry=Expiry(20.0), max_calls=5),
    )


def _go(deps: ConsultDeps, event: str = "1907") -> ConsultRecord:
    return run(consult(_input(event), deps))


def test_a_valid_say_is_submitted_and_acted() -> None:
    record = _go(_deps(FakeClock(), _answer_ask(ANSWER_SAY)))
    assert record.outcome == "acted"
    assert record.request is not None and record.request.action_type == "talk"


def test_a_valid_nothing_is_chose_and_submits_nothing() -> None:
    submitted: list[ActionRequest] = []
    record = _go(_deps(FakeClock(), _answer_ask(ANSWER_NOTHING), submit=_accepting(submitted)))
    assert record.outcome == "chose"
    assert submitted == []


def test_transport_failures_exhaust_three_attempts_then_fall_back() -> None:
    clock = FakeClock()
    record = _go(_deps(clock, _answer_ask(BackendFailure(reason="unreachable"))))
    assert (record.outcome, record.cause) == ("fell_back", "transport")
    assert len(record.attempts) == 3
    assert len(clock.sleeps) == 2  # two retries, each slept through the injected sleep


def test_an_unauthorized_answer_is_not_retried() -> None:
    clock = FakeClock()
    record = _go(_deps(clock, _answer_ask(BackendFailure(reason="unauthorized"))))
    assert (record.outcome, record.cause) == ("fell_back", "transport")
    assert len(record.attempts) == 1
    assert clock.sleeps == []


def test_content_failures_exhaust_two_reasks_then_fall_back() -> None:
    record = _go(_deps(FakeClock(), _answer_ask("hello there")))
    assert (record.outcome, record.cause) == ("fell_back", "content")
    assert len(record.attempts) == 3  # the first answer and two re-asks


def test_semantic_refusals_exhaust_one_replan_then_fall_back() -> None:
    submits: list[ActionRequest] = []

    async def refuse(request: ActionRequest) -> Answered | RefusedRequest:
        submits.append(request)
        return _rejected()

    record = _go(_deps(FakeClock(), _answer_ask(ANSWER_SAY), submit=refuse))
    assert (record.outcome, record.cause) == ("fell_back", "semantic")
    assert len(submits) == 2  # the first submit and one re-plan


def test_the_call_cap_ends_the_consult_at_max_calls() -> None:
    seen: list[CompletionRequest] = []
    deps = _deps(
        FakeClock(),
        _answer_ask(BackendFailure(reason="unreachable"), seen),
        limits=ConsultLimits(expiry=Expiry(20.0), max_calls=2),
    )
    record = _go(deps)
    assert (record.outcome, record.cause) == ("fell_back", "cap")
    assert len(seen) == 2


def test_a_slow_model_is_cut_by_the_deadline_and_no_sleep_passes_it() -> None:
    clock = FakeClock()

    async def slow(request: CompletionRequest, timeout: float) -> GateOutcome:
        clock.now += 30.0  # the call takes longer than the whole deadline
        return Failed(BackendFailure(reason="timeout"))

    record = _go(_deps(clock, slow))
    assert (record.outcome, record.cause) == ("fell_back", "deadline")
    assert all(seconds <= 20.0 for seconds in clock.sleeps)


def test_a_deadline_reached_after_a_call_still_falls_back_with_cause_deadline() -> None:
    # #822 review: the other half of the 2026-12-12 rule (#821). Only a deadline reached before the FIRST call is
    # `stale`; once a call was made, a deadline found at the next attempt ends `fell_back` (cause `deadline`), so the
    # runner hands the seat back. Here the first call fails transiently and the retry's sleep wakes past the expiry.
    clock = FakeClock()

    async def late(seconds: float) -> None:
        clock.sleeps.append(seconds)
        clock.now += seconds + 30.0  # woke well after the expiry

    deps = replace(_deps(clock, _answer_ask(BackendFailure(reason="unreachable"))), sleep=late)
    record = _go(deps)
    assert (record.outcome, record.cause, len(record.attempts)) == ("fell_back", "deadline", 1)


def test_a_stall_between_the_deadline_check_and_the_send_is_stale() -> None:
    # #822 review R1: the consult checks the deadline, then builds and sends the request. When the expiry passes in
    # between, the gateway sends nothing (`queue_timeout`, no slot in time): no request reached the model, so the
    # consult is `stale`, as a deadline before the first call is, not `fell_back`. Decided by the attempts, not by
    # the call count, which already counts the unsent call.
    clock = FakeClock()

    async def stalled(request: CompletionRequest, timeout: float) -> GateOutcome:
        clock.now += 25.0  # the expiry passed before the request could be sent
        return Failed(BackendFailure(reason="queue_timeout"))

    record = _go(_deps(clock, stalled))
    assert (record.outcome, record.cause, len(record.attempts)) == ("stale", "deadline", 1)


def test_a_budget_refusal_is_budget_and_is_not_retried() -> None:
    refusal = BudgetRefusal(limit="calls_per_wall_hour", spent=20, asked=1, ceiling=20)

    async def refused(request: CompletionRequest, timeout: float) -> GateOutcome:
        return Refused(refusal)

    record = _go(_deps(FakeClock(), refused))
    assert record.outcome == "budget"
    assert len(record.attempts) == 1


def test_a_lost_seat_is_disconnected() -> None:
    async def lost(request: ActionRequest) -> Answered | RefusedRequest:
        raise MineWorldError("the seat is lost")

    record = _go(_deps(FakeClock(), _answer_ask(ANSWER_SAY), submit=lost))
    assert record.outcome == "disconnected"


def test_a_newer_line_before_the_submit_drops_the_proposal() -> None:
    submitted: list[ActionRequest] = []
    record = _go(
        _deps(FakeClock(), _answer_ask(ANSWER_SAY), submit=_accepting(submitted), current=False)
    )
    assert record.outcome == "dropped"
    assert submitted == []


def test_a_frame_refusal_falls_back_with_cause_frame_and_is_not_retried() -> None:
    async def paused(request: ActionRequest) -> Answered | RefusedRequest:
        return RefusedRequest(code="paused", detail=None)

    record = _go(_deps(FakeClock(), _answer_ask(ANSWER_SAY), submit=paused))
    assert (record.outcome, record.cause) == ("fell_back", "frame")
    assert len(record.attempts) == 1


def _rate_limited(retry_after_ms: int) -> RefusedRequest:
    return RefusedRequest(code="rate_limited", detail=None, retry_after_ms=retry_after_ms)


def test_a_rate_limited_submit_waits_at_least_retry_after_and_sends_the_same_request_again() -> (
    None
):
    """D-P6b-35: the server's per-seat budget (S27-a) is transport backoff on the submit. The model is
    asked once, the request is sent again unchanged after at least `retry_after_ms`, and it acts."""
    clock = FakeClock()
    seen: list[CompletionRequest] = []
    submitted: list[ActionRequest] = []
    answers = iter([_rate_limited(7_250), _accepted()])

    async def limited_then_accept(request: ActionRequest) -> Answered | RefusedRequest:
        submitted.append(request)
        return next(answers)

    record = _go(_deps(clock, _answer_ask(ANSWER_SAY, seen), submit=limited_then_accept))
    assert record.outcome == "acted"
    assert len(seen) == 1  # never a content re-ask, never a second model call
    assert len(submitted) == 2 and submitted[0] == submitted[1]
    assert len(clock.sleeps) == 1 and clock.sleeps[0] >= 7.25
    assert [attempt.layer for attempt in record.attempts] == ["transport", "none"]
    failure = record.attempts[0].failure
    assert failure is not None and (failure.cls, failure.reason) == ("transport", "rate_limited")
    assert breaker_outcome(record) == "success"


def test_a_rate_limit_that_outlasts_the_transport_layer_falls_back_uncounted_by_the_breaker() -> (
    None
):
    clock = FakeClock()
    seen: list[CompletionRequest] = []

    async def always_limited(request: ActionRequest) -> Answered | RefusedRequest:
        return _rate_limited(100)

    record = _go(_deps(clock, _answer_ask(ANSWER_SAY, seen), submit=always_limited))
    assert (record.outcome, record.cause) == ("fell_back", "frame")
    assert len(seen) == 1
    assert len(clock.sleeps) == 2  # the transport layer's three attempts: two waits
    assert breaker_outcome(record) is None


def test_a_retry_after_beyond_the_deadline_falls_back_without_waiting() -> None:
    clock = FakeClock()

    async def limited(request: ActionRequest) -> Answered | RefusedRequest:
        return _rate_limited(60_000)

    record = _go(_deps(clock, _answer_ask(ANSWER_SAY), submit=limited))
    assert (record.outcome, record.cause) == ("fell_back", "frame")
    assert clock.sleeps == []


def test_a_replan_is_built_with_the_refusal_as_feedback() -> None:
    seen: list[CompletionRequest] = []
    answers = iter([_rejected(), _accepted()])

    async def refuse_then_accept(request: ActionRequest) -> Answered | RefusedRequest:
        return next(answers)

    _go(_deps(FakeClock(), _answer_ask(ANSWER_SAY, seen), submit=refuse_then_accept))
    assert len(seen) == 2
    # FR-1 §4.6 (N3): the re-ask relays the wire's own refusal, the kernel kind's snake-case name here.
    assert seen[1].messages[-1].text.startswith("The world refused your choice: busy.")


def test_breaker_counts_success_and_failure_and_nothing_else() -> None:
    def record(outcome: str, cause: str | None) -> ConsultRecord:
        return ConsultRecord(
            outcome=outcome,  # type: ignore[arg-type]
            cause=cause,  # type: ignore[arg-type]
            attempts=(),
            proposal=None,
            request=None,
        )

    expected: list[tuple[ConsultRecord, BreakerOutcome | None]] = [
        (record("acted", None), "success"),
        (record("chose", None), "success"),
        (record("fell_back", "transport"), "failure"),
        (record("fell_back", "content"), "failure"),
        (record("fell_back", "semantic"), "failure"),
        (record("fell_back", "deadline"), "failure"),
        (record("budget", "budget"), None),
        (record("disconnected", "disconnected"), None),
        (record("dropped", None), None),
        (record("fell_back", "frame"), None),
    ]
    for sample, counted in expected:
        assert breaker_outcome(sample) == counted, (sample.outcome, sample.cause)


def test_seeded_thirty_percent_garbage_resolves_every_consult_within_bounds() -> None:
    """AP6-4: 1 000 consults; every one terminal; at most five calls each; fallback share at most 5 %."""
    script = garbage_script(
        seed=7, garbage_permille=300, failure_permille=0, valid_answer=ANSWER_NOTHING
    )

    async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
        return as_gate(script(request))

    fell_back = 0
    for index in range(1000):
        record = _go(_deps(FakeClock(), ask), event=str(10_000 + index))
        assert record.outcome in (
            "acted",
            "chose",
            "fell_back",
            "budget",
            "disconnected",
            "dropped",
        )
        assert len(record.attempts) <= 5
        if record.outcome == "fell_back":
            fell_back += 1
    assert fell_back * 100 <= 5 * 1000  # at most 5 %


# ── The absolute deadline (DM-20261127-3 C1, §4.4) ──────────────────────────────────────────────────────────


def test_the_consult_spends_the_expiry_it_is_given_and_starts_no_fresh_deadline() -> None:
    # The trigger was received at 0 and waited 15 s before its consult: the model is asked with 5 s left, not
    # with a fresh 20 s; and a consult whose expiry has passed asks nothing.
    clock = FakeClock()
    clock.now = 15.0
    bounds: list[float] = []

    async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
        bounds.append(timeout)
        return as_gate(_completion(ANSWER_NOTHING))

    assert _go(_deps(clock, ask)).outcome == "chose"
    assert bounds == [5.0]
    clock.now = 20.0
    record = _go(_deps(clock, ask))
    # #821 (operator, 2026-12-12): no call was made, so the trigger only aged out: `stale`, not a fallback.
    assert (record.outcome, record.cause, record.attempts) == ("stale", "deadline", ())
    assert bounds == [5.0]


def test_an_answer_that_arrives_at_or_after_the_expiry_is_not_submitted() -> None:
    clock = FakeClock()
    submitted: list[ActionRequest] = []

    async def late(request: CompletionRequest, timeout: float) -> GateOutcome:
        clock.now += 20.0  # the backend answers exactly at the expiry
        return as_gate(_completion(ANSWER_SAY))

    record = _go(_deps(clock, late, submit=_accepting(submitted)))
    assert (record.outcome, record.cause) == ("fell_back", "deadline")
    assert submitted == []
    assert len(record.attempts) == 1 and record.attempts[0].text == ANSWER_SAY


def test_a_submit_that_finds_the_expiry_passed_under_the_lock_is_not_sent() -> None:
    async def expired(request: ActionRequest) -> Answered | RefusedRequest | Expired:
        return EXPIRED

    record = _go(_deps(FakeClock(), _answer_ask(ANSWER_SAY), submit=expired))
    assert (record.outcome, record.cause, record.request) == ("fell_back", "deadline", None)
    assert record.proposal is not None


def test_a_rate_limit_wait_that_overruns_the_expiry_sends_nothing_more() -> None:
    # A wall sleep can overrun what it was asked for. The rate-limit wait (7.25 s, within the 20 s) ends past the
    # expiry, so the same request is not sent again.
    clock = FakeClock()
    submitted: list[ActionRequest] = []

    async def limited(request: ActionRequest) -> Answered | RefusedRequest:
        submitted.append(request)
        return _rate_limited(7_250)

    async def overrun(seconds: float) -> None:
        clock.sleeps.append(seconds)
        clock.now += 25.0

    deps = _deps(clock, _answer_ask(ANSWER_SAY), submit=limited)
    record = _go(replace(deps, sleep=overrun))
    assert (record.outcome, record.cause) == ("fell_back", "deadline")
    assert len(submitted) == 1

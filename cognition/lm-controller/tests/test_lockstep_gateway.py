"""The gateway under `run --cognition` (MA-3b §4.4 rules 2 and 3): wall time never decides what a seat does.

A wall ceiling waits instead of refusing; a failed call is sent again, as the identical request, below the consult,
and after `attempts` failures the process reports the model unavailable; a world-day ceiling still refuses, because
it is a function of world days. Without the lockstep rule the gateway is unchanged (the existing budget suites).
"""

from __future__ import annotations

from pathlib import Path

import pytest
from mineworld_sdk.wire.ids import EntityKey, WorldInstanceId
from support import completion, request, run

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.gateway import (
    Budget,
    Completed,
    Lockstep,
    ModelGateway,
    ModelUnavailable,
    Refused,
)
from mineworld_cognition.record import Cassette, RecordingBackend

ALICE = EntityKey("alice")
INSTANCE = WorldInstanceId("1a2b3c4d5e6f70819293a4b5c6d7e8f9")


class SteppedClock:
    """The wall clock, moved only by the lockstep rule's sleeps."""

    def __init__(self) -> None:
        self.wall = 1_700_000_000
        self.sleeps: list[float] = []

    def now(self) -> int:
        return self.wall

    async def sleep(self, seconds: float) -> None:
        self.sleeps.append(seconds)
        self.wall += int(seconds)


def gateway(
    backend: ScriptedBackend | RecordingBackend,
    clock: SteppedClock,
    *,
    policy: BudgetPolicy | None = None,
    attempts: int = 3,
) -> ModelGateway:
    rule = Lockstep(attempts=attempts, sleep=clock.sleep, backoff_s=1.0, wall_wait_s=600.0)
    return ModelGateway(backend, Budget.of(policy or BudgetPolicy(), MemoryLedger(), clock, rule))


def test_a_wall_ceiling_waits_until_its_window_frees_instead_of_refusing() -> None:
    clock = SteppedClock()
    backend = ScriptedBackend(lambda _: completion("ok"))
    gate = gateway(backend, clock, policy=BudgetPolicy(calls_per_wall_hour=1))

    async def calls() -> list[object]:
        return [await gate.complete(ALICE, request(f"call {n}")) for n in range(3)]

    outcomes = run(calls())
    assert all(isinstance(outcome, Completed) for outcome in outcomes), outcomes
    assert backend.calls == 3
    # Each call after the first waited out the rolling hour on the wall clock, in 600 s sleeps.
    assert sum(clock.sleeps) >= 2 * 3_600
    assert set(clock.sleeps) == {600.0}


def test_a_failed_call_is_sent_again_identically_and_one_completion_is_recorded(
    tmp_path: Path,
) -> None:
    answers: list[Completion | BackendFailure] = [
        BackendFailure(reason="timeout"),
        BackendFailure(reason="unreachable"),
        completion("third time"),
    ]
    seen: list[CompletionRequest] = []

    def script(asked: CompletionRequest) -> Completion | BackendFailure:
        seen.append(asked)
        return answers.pop(0)

    cassette = tmp_path / "lockstep.jsonl"
    recorder = RecordingBackend(ScriptedBackend(script), cassette, binding="local", model="m")
    clock = SteppedClock()
    gate = gateway(recorder, clock)

    async def once() -> object:
        try:
            return await gate.complete(ALICE, request("hello"))
        finally:
            await recorder.aclose()

    outcome = run(once())
    assert isinstance(outcome, Completed)
    assert outcome.completion.text == "third time"
    assert len(seen) == 3 and seen[0] == seen[1] == seen[2], "the identical request each time"
    assert clock.sleeps == [1.0, 2.0], "backed off, on the wall clock"
    loaded = Cassette.load(cassette)
    assert len(loaded.entries) == 1, "a failure is never recorded; the completion once"


def test_a_model_that_keeps_failing_is_unavailable_after_its_attempts() -> None:
    backend = ScriptedBackend(lambda _: BackendFailure(reason="timeout"))
    clock = SteppedClock()
    gate = gateway(backend, clock, attempts=3)
    with pytest.raises(ModelUnavailable, match="failed 3 times; the last: timeout"):
        run(gate.complete(ALICE, request("hello")))
    assert backend.calls == 3


def test_a_world_day_ceiling_still_refuses_in_lockstep() -> None:
    backend = ScriptedBackend(lambda _: completion("ok"))
    clock = SteppedClock()
    gate = gateway(backend, clock, policy=BudgetPolicy(calls_per_world_day=1))

    async def calls() -> list[object]:
        return [
            await gate.complete(ALICE, request(f"{n}"), world_at=100 + n, world_instance=INSTANCE)
            for n in range(2)
        ]

    first, second = run(calls())
    assert isinstance(first, Completed)
    assert isinstance(second, Refused) and second.refusal.limit == "calls_per_world_day"
    assert clock.sleeps == [], "a world-day refusal is returned, never waited on"


def test_without_the_lockstep_rule_a_failure_is_returned_once() -> None:
    backend = ScriptedBackend(lambda _: BackendFailure(reason="timeout"))
    gate = ModelGateway(backend, Budget.of(BudgetPolicy(), MemoryLedger(), SteppedClock()))
    outcome = run(gate.complete(ALICE, request("hello")))
    assert type(outcome).__name__ == "Failed"
    assert backend.calls == 1

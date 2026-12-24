"""AP5-7: budgets on wall time, decided before everything, durable across a restart (ARC-57)."""

from __future__ import annotations

import ast
import asyncio
import time
from pathlib import Path
from typing import assert_never

import pytest
from mineworld_sdk.wire.ids import EntityKey, WorldInstanceId
from support import completion, request, run

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Message,
    Sampling,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import BudgetPolicy, Ledger, MemoryLedger, SqliteLedger
from mineworld_cognition.gateway import (
    Budget,
    Completed,
    Failed,
    GateOutcome,
    ModelGateway,
    Refused,
)
from mineworld_cognition.memory.retention.assisted import Exhausted, SummaryGateway
from mineworld_cognition.record import Cassette, RecordingBackend, ReplayBackend
from mineworld_cognition.summary_boundary import SummaryBoundaryGateway

ALICE = EntityKey("alice")
BOB = EntityKey("bob")
SOURCE = Path(__file__).resolve().parent.parent / "src" / "mineworld_cognition"


class FakeClock:
    def __init__(self, now: int = 1_000_000) -> None:
        self.at = now

    def now(self) -> int:
        return self.at


def _describe(outcome: GateOutcome) -> str:
    # Every consumer matches the outcome exhaustively; pyright checks the assert_never.
    match outcome:
        case Completed(completion=answer):
            return f"completed:{answer.text}"
        case Refused(refusal=refusal):
            return f"refused:{refusal.limit}"
        case Failed(failure=failure):
            return f"failed:{failure.reason}"
        case _:
            assert_never(outcome)


def _gateway(
    backend: ScriptedBackend | RecordingBackend | ReplayBackend,
    ledger: Ledger,
    clock: FakeClock,
    policy: BudgetPolicy | None = None,
) -> ModelGateway:
    return ModelGateway(backend, Budget.of(policy or BudgetPolicy(), ledger, clock))


def _answer(call: CompletionRequest) -> Completion:
    return completion(call.messages[0].text)


def test_the_21st_call_in_a_wall_hour_is_refused_before_the_backend() -> None:
    # (i) and (ii); P5-2: a refused call never reaches the backend.
    clock = FakeClock()
    backend = ScriptedBackend(_answer)
    gateway = _gateway(backend, MemoryLedger(), clock)

    async def session() -> list[str]:
        outcomes = [await gateway.complete(ALICE, request(f"q{i}")) for i in range(21)]
        outcomes.append(await gateway.complete(BOB, request("bob")))
        clock.at += 3601
        outcomes.append(await gateway.complete(ALICE, request("later")))
        return [_describe(outcome) for outcome in outcomes]

    described = run(session())
    assert described[:20] == [f"completed:q{i}" for i in range(20)]
    assert described[20] == "refused:calls_per_wall_hour"
    assert described[21] == "completed:bob"  # another seat is unaffected
    assert described[22] == "completed:later"  # the window rolled after 3 601 wall seconds
    assert backend.calls == 22  # 20 + bob + later: the refused call never reached it


def test_affords_answers_the_precheck_without_a_call_a_charge_or_a_notice() -> None:
    """B2 §4: the consult asks before an attribution re-ask whether the ledger would admit one more call."""
    clock = FakeClock()
    backend = ScriptedBackend(_answer)
    ledger = MemoryLedger()
    gateway = _gateway(backend, ledger, clock, BudgetPolicy(calls_per_wall_hour=2))

    async def session() -> list[bool]:
        seen = [gateway.affords(ALICE, request("a"))]
        await gateway.complete(ALICE, request("a"))
        seen.append(gateway.affords(ALICE, request("b")))
        await gateway.complete(ALICE, request("b"))
        seen.append(gateway.affords(ALICE, request("c")))
        seen.append(gateway.affords(BOB, request("c")))
        return seen

    assert run(session()) == [True, True, False, True]
    assert backend.calls == 2, "asking never calls"
    assert ledger.window(ALICE, clock.now(), 3600).calls == 2, "asking never charges"


def test_a_call_that_could_exceed_the_daily_tokens_is_refused_before_it_is_made() -> None:
    # (iii): the reservation is the estimated input plus every output token the call may use.
    backend = ScriptedBackend(
        lambda call: completion("x", input_tokens=10_000, output_tokens=9_000)
    )
    gateway = _gateway(backend, MemoryLedger(), FakeClock())

    async def session() -> list[str]:
        first = await gateway.complete(ALICE, request("a", max_output_tokens=1000))
        # 19 000 spent; 4 + 12 000 more would exceed 30 000.
        second = await gateway.complete(ALICE, request("b", max_output_tokens=12_000))
        third = await gateway.complete(ALICE, request("c", max_output_tokens=10_000))
        return [_describe(first), _describe(second), _describe(third)]

    assert run(session()) == [
        "completed:x",
        "refused:tokens_per_wall_day",
        "completed:x",
    ]
    assert backend.calls == 2


def test_the_sqlite_ledger_survives_a_restart(tmp_path: Path) -> None:
    # (iv): 20 calls, the ledger closed and reopened, and the 21st refused.
    path = tmp_path / "state" / "budget.sqlite"
    clock = FakeClock()
    ledger = SqliteLedger(path)
    gateway = _gateway(ScriptedBackend(_answer), ledger, clock)

    async def twenty() -> None:
        for i in range(20):
            assert isinstance(await gateway.complete(ALICE, request(f"q{i}")), Completed)

    run(twenty())
    ledger.close()
    reopened = SqliteLedger(path)
    restarted = _gateway(ScriptedBackend(_answer), reopened, clock)
    outcome = run(restarted.complete(ALICE, request("21st")))
    reopened.close()
    assert _describe(outcome) == "refused:calls_per_wall_hour"


def test_no_budget_code_reads_simulated_time() -> None:
    # (v), P5-3: budget.py and gateway.py import nothing from the world contract and take no WorldTime. The
    # world-day ceilings (MA-3a) read only the integer `world_at` a caller passes, never an Observation itself.
    for name in ("budget.py", "gateway.py"):
        tree = ast.parse((SOURCE / name).read_text(encoding="utf-8"))
        for node in ast.walk(tree):
            if isinstance(node, ast.ImportFrom):
                assert node.module is not None
                assert "contract" not in node.module, f"{name} imports {node.module}"
            if isinstance(node, ast.Name | ast.Attribute):
                text = node.id if isinstance(node, ast.Name) else node.attr
                assert text not in ("WorldTime", "sim_time", "observation"), f"{name}: {text}"


def test_a_third_concurrent_call_waits_and_calls_are_admitted_first_in_first_out() -> None:
    # (vi): max_in_flight = 2.
    started: list[str] = []
    in_flight = 0
    peak = 0

    class Holding:
        def __init__(self) -> None:
            self.release: dict[str, asyncio.Event] = {}

        async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
            nonlocal in_flight, peak
            name = request.messages[0].text
            started.append(name)
            in_flight += 1
            peak = max(peak, in_flight)
            await self.release.setdefault(name, asyncio.Event()).wait()
            in_flight -= 1
            return completion(name)

        async def aclose(self) -> None:
            return None

    backend = Holding()
    gateway = ModelGateway(backend, Budget.of(BudgetPolicy(), MemoryLedger(), FakeClock()))
    names = ["a", "b", "c", "d", "e"]

    async def session() -> list[str]:
        tasks = [asyncio.create_task(gateway.complete(ALICE, request(name))) for name in names]
        for _ in range(5):
            await asyncio.sleep(0)
        assert started == ["a", "b"]  # c, d and e wait
        for name in names:
            backend.release.setdefault(name, asyncio.Event()).set()
            for _ in range(5):
                await asyncio.sleep(0)
        return [_describe(outcome) for outcome in await asyncio.gather(*tasks)]

    assert run(session()) == [f"completed:{name}" for name in names]
    assert started == names
    assert peak == 2


def test_a_call_past_the_timeout_fails_and_is_charged() -> None:
    # (vii): the test sets call_timeout_s = 1; the scripted backend sleeps 5 s.
    ledger = MemoryLedger()
    clock = FakeClock()
    backend = ScriptedBackend(_answer, delay_s=5)
    gateway = _gateway(backend, ledger, clock, BudgetPolicy(call_timeout_s=1))
    began = time.monotonic()
    outcome = run(gateway.complete(ALICE, request("slow")))
    assert time.monotonic() - began < 2
    assert _describe(outcome) == "failed:timeout"
    window = ledger.window(ALICE, clock.now(), 3600)
    assert (window.calls, window.tokens) == (1, 0)


def test_a_caller_deadline_cuts_the_call_and_it_is_charged_as_a_timeout() -> None:
    # F-P6-1 (C4): the caller's timeout_s is the smaller bound; the cut call is one call, no tokens.
    ledger = MemoryLedger()
    clock = FakeClock()
    backend = ScriptedBackend(_answer, delay_s=5)
    gateway = _gateway(backend, ledger, clock, BudgetPolicy(call_timeout_s=20))
    began = time.monotonic()
    outcome = run(gateway.complete(ALICE, request("slow"), timeout_s=0.5))
    assert time.monotonic() - began < 2
    assert _describe(outcome) == "failed:timeout"
    window = ledger.window(ALICE, clock.now(), 3600)
    assert (window.calls, window.tokens) == (1, 0)


def test_record_then_replay_across_a_restart_with_the_sqlite_ledger(tmp_path: Path) -> None:
    # Integration: record through the gateway, "restart" (new objects, the same files), replay; the
    # completions are identical and the ledger continues from where it was.
    cassette = tmp_path / "round-trip.jsonl"
    ledger_path = tmp_path / "budget.sqlite"
    clock = FakeClock()
    asked = [request("one"), request("two"), request("one")]

    ledger = SqliteLedger(ledger_path)
    recorder = RecordingBackend(
        ScriptedBackend(_answer), cassette, binding="local", model="test-model"
    )
    gateway = _gateway(recorder, ledger, clock)

    async def ask(target: ModelGateway) -> list[str]:
        outcomes = [_describe(await target.complete(ALICE, call)) for call in asked]
        await target.aclose()
        return outcomes

    recorded = run(ask(gateway))
    ledger.close()

    reopened = SqliteLedger(ledger_path)
    replayed = run(ask(_gateway(ReplayBackend(Cassette.load(cassette)), reopened, clock)))
    window = reopened.window(ALICE, clock.now(), 3600)
    reopened.close()
    assert replayed == recorded == ["completed:one", "completed:two", "completed:one"]
    assert (window.calls, window.tokens) == (6, 6 * 15)


class _Held:
    """A backend whose calls each wait until the test releases them by name; it records every start."""

    def __init__(self) -> None:
        self.started: list[str] = []
        self.release: dict[str, asyncio.Event] = {}

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        name = request.messages[0].text
        self.started.append(name)
        await self.release.setdefault(name, asyncio.Event()).wait()
        return completion(name)

    async def aclose(self) -> None:
        return None


def _one_slot(
    backend: _Held, ledger: MemoryLedger, clock: FakeClock
) -> tuple[ModelGateway, Budget]:
    budget = Budget.of(BudgetPolicy(max_in_flight=1), ledger, clock)
    return ModelGateway(backend, budget), budget


def test_a_call_that_expires_in_the_queue_never_reaches_the_backend_and_the_next_one_gets_the_slot() -> (
    None
):
    # DM-20261127-3 C1 (§4.4, §4.7): the caller's bound starts before the in-flight slot. Bob's consult has
    # 0.2 s left while Alice's call holds the only slot: it ends uncharged without reaching the backend, holds
    # nothing, and Bob's next call gets the slot Alice frees. Before the fix the bound wrapped only the backend,
    # so Bob's call waited for the slot as long as Alice's call ran.
    ledger = MemoryLedger()
    clock = FakeClock()
    backend = _Held()
    gateway, budget = _one_slot(backend, ledger, clock)

    async def session() -> tuple[str, str, str]:
        first = asyncio.create_task(gateway.complete(ALICE, request("alice")))
        await asyncio.sleep(0)
        queued = await asyncio.wait_for(
            gateway.complete(BOB, request("bob"), timeout_s=0.2), timeout=2
        )
        backend.release.setdefault("alice", asyncio.Event()).set()
        backend.release.setdefault("third", asyncio.Event()).set()
        third = await asyncio.wait_for(gateway.complete(BOB, request("third"), timeout_s=5), 2)
        return _describe(await first), _describe(queued), _describe(third)

    assert run(session()) == ("completed:alice", "failed:queue_timeout", "completed:third")
    assert backend.started == ["alice", "third"]
    bob = ledger.window(BOB, clock.now(), 3600)
    assert bob.calls == 1  # the third call only: the expired one cost nothing
    assert budget.reservations.held(BOB).calls == 0


def test_a_call_cancelled_before_its_slot_costs_nothing_and_holds_nothing() -> None:
    ledger = MemoryLedger()
    clock = FakeClock()
    backend = _Held()
    gateway, budget = _one_slot(backend, ledger, clock)

    async def session() -> str:
        first = asyncio.create_task(gateway.complete(ALICE, request("alice")))
        await asyncio.sleep(0)
        queued = asyncio.create_task(gateway.complete(BOB, request("bob")))
        await asyncio.sleep(0)
        queued.cancel()
        cancelled = (await asyncio.gather(queued, return_exceptions=True))[0]
        assert isinstance(cancelled, asyncio.CancelledError)
        backend.release.setdefault("alice", asyncio.Event()).set()
        backend.release.setdefault("after", asyncio.Event()).set()
        await first
        return _describe(await asyncio.wait_for(gateway.complete(BOB, request("after")), 2))

    assert run(session()) == "completed:after"
    assert backend.started == ["alice", "after"]
    assert ledger.window(BOB, clock.now(), 3600).calls == 1  # "after" only
    assert budget.reservations.held(BOB).calls == 0


def test_a_call_cancelled_in_the_backend_is_charged_once_at_its_start_and_frees_its_slot() -> None:
    # §4.7: a started backend call costs exactly one call, also when it is cancelled, charged at the moment it
    # reached the backend. Bob's call is admitted (pre-checked) at t0 and reaches the backend two wall hours
    # later, after Alice's call frees the slot; the charge must sit in the hour of its start. Before the fix a
    # cancelled call was never charged, and a charge was dated at the pre-check.
    ledger = MemoryLedger()
    clock = FakeClock()
    backend = _Held()
    gateway, budget = _one_slot(backend, ledger, clock)

    async def session() -> str:
        first = asyncio.create_task(gateway.complete(ALICE, request("alice")))
        await asyncio.sleep(0)
        queued = asyncio.create_task(gateway.complete(BOB, request("bob")))
        await asyncio.sleep(0)
        clock.at += 7200
        backend.release.setdefault("alice", asyncio.Event()).set()
        await first
        for _ in range(5):
            await asyncio.sleep(0)
        assert backend.started == ["alice", "bob"]
        queued.cancel()
        cancelled = (await asyncio.gather(queued, return_exceptions=True))[0]
        assert isinstance(cancelled, asyncio.CancelledError)  # not swallowed
        backend.release.setdefault("after", asyncio.Event()).set()
        return _describe(await asyncio.wait_for(gateway.complete(ALICE, request("after")), 2))

    assert run(session()) == "completed:after"  # the slot was freed
    bob = ledger.window(BOB, clock.now(), 3600)
    assert (bob.calls, bob.tokens) == (1, 0)
    assert budget.reservations.held(BOB).calls == 0


def test_a_summary_queued_behind_a_consult_past_call_timeout_s_fails_uncharged_instead_of_waiting() -> (
    None
):
    # Red-team follow-up on #547: an assisted seat's summary request goes through the router's shared budget
    # (`ModelGateway.sharing(SummaryBoundaryGateway)`, then the host's `SummaryGateway`) with no caller bound,
    # so `call_timeout_s` (1 s here) bounds its wait for the only slot, held by a consult. It ends as an
    # outcome, `Failed(queue_timeout)`, not an exception: it reached no backend, costs no call and holds
    # nothing, and the pass's own allowance counts it as asked. Before C1 it waited as long as the consult ran.
    ledger = MemoryLedger()
    clock = FakeClock()
    backend = _Held()
    budget = Budget.of(BudgetPolicy(max_in_flight=1, call_timeout_s=1), ledger, clock)
    consults = ModelGateway(backend, budget)
    summaries = SummaryGateway(consults.sharing(SummaryBoundaryGateway), ALICE, calls_left=2)
    summarize = CompletionRequest(
        purpose="summarize",
        messages=(Message(role="user", text="summary"),),
        sampling=Sampling(temperature_milli=0, max_output_tokens=64, seed=1),
    )

    consult_done = asyncio.Event()

    async def consult_holding_the_slot() -> None:
        # A consult in its backend call holds the one slot (its own bound is not what this test is about).
        async with budget.limiter:
            await consult_done.wait()

    async def session() -> tuple[str, float, str]:
        holder = asyncio.create_task(consult_holding_the_slot())
        await asyncio.sleep(0)
        began = time.monotonic()
        queued = await asyncio.wait_for(summaries.complete(summarize), timeout=5)
        waited = time.monotonic() - began
        consult_done.set()
        await holder
        backend.release.setdefault("after", asyncio.Event()).set()
        after = await consults.complete(ALICE, request("after"))
        assert not isinstance(queued, Exhausted)
        return _describe(queued), waited, _describe(after)

    queued, waited, after = run(session())
    assert (queued, after) == (
        "failed:queue_timeout",
        "completed:after",
    )  # the slot is usable again
    assert 0.9 <= waited < 3
    assert backend.started == ["after"]  # the summary never reached the backend
    assert ledger.window(ALICE, clock.now(), 3600).calls == 1  # "after" only
    assert budget.reservations.held(ALICE).calls == 0
    assert summaries.calls_made == 1


def test_a_stop_during_an_in_flight_consult_cancels_it_and_charges_its_started_call() -> None:
    # Red team #565, gate 3 (HIGH): the seat runs each consult through `Pending.unless_preempted`. A stop (SIGINT,
    # D-P6-43) cancels the task awaiting it; before the fix the inner consult ran on after the seat had left, and its
    # started model call failed to charge on the closed ledger. Now the inner consult is cancelled and awaited, the
    # cancellation is re-raised, and the started call is charged once.
    from mineworld_sdk.wire.ids import EntityId, EventId

    from mineworld_cognition.controller.prompt import Trigger
    from mineworld_cognition.controller.triggers import Pending

    ledger = MemoryLedger()
    clock = FakeClock()
    backend = _Held()
    gateway, budget = _one_slot(backend, ledger, clock)
    said = Trigger(event=EventId("1"), kind="spoken_to", speaker=EntityId("20"), words="hello")

    async def session() -> tuple[bool, bool]:
        pending = Pending()
        inner_done: list[bool] = []

        async def consult() -> object:
            try:
                return await gateway.complete(ALICE, request("alice"))
            finally:
                inner_done.append(True)

        outer = asyncio.create_task(pending.unless_preempted(consult(), said))
        for _ in range(5):
            await asyncio.sleep(0)
        assert backend.started == ["alice"], "the model call has started"
        outer.cancel()
        stopped = (await asyncio.gather(outer, return_exceptions=True))[0]
        return isinstance(stopped, asyncio.CancelledError), inner_done == [True]

    assert run(session()) == (True, True), "the stop is re-raised, and the consult ended with it"
    alice = ledger.window(ALICE, clock.now(), 3600)
    assert (alice.calls, alice.tokens) == (1, 0), "the started call is charged once"
    assert budget.reservations.held(ALICE).calls == 0


def test_a_refusal_says_once_per_seat_and_ceiling_which_budget_and_how_to_raise_it(
    capsys: pytest.CaptureFixture[str],
) -> None:
    # Trial A (main 68a312f05): refusals were silent. The first refusal of a seat and ceiling prints one
    # line; later ones in the same window do not; another seat, and the next window, print again.
    clock = FakeClock()
    backend = ScriptedBackend(_answer)
    gateway = _gateway(backend, MemoryLedger(), clock, BudgetPolicy(calls_per_wall_hour=1))

    async def session() -> list[str]:
        outcomes = [await gateway.complete(ALICE, request(f"q{i}")) for i in range(4)]
        outcomes.append(await gateway.complete(BOB, request("b0")))
        outcomes.append(await gateway.complete(BOB, request("b1")))
        clock.at += 1800  # the hour has not passed since the first notice: still quiet
        outcomes.append(await gateway.complete(ALICE, request("half")))
        clock.at += 1801  # an hour and a second after the first notice: the window rolled
        outcomes.append(await gateway.complete(ALICE, request("next")))
        outcomes.append(await gateway.complete(ALICE, request("again")))
        return [_describe(outcome) for outcome in outcomes]

    described = run(session())
    assert described.count("refused:calls_per_wall_hour") == 6
    lines = [line for line in capsys.readouterr().err.splitlines() if "budget reached" in line]
    assert lines == [
        "[cognition] alice: budget reached: calls_per_wall_hour 1 of 1 calls used in the rolling hour "
        "(this call asked 1 more); no model call until the window frees. "
        "Raise [budgets] calls_per_wall_hour in the cognition configuration.",
        "[cognition] bob: budget reached: calls_per_wall_hour 1 of 1 calls used in the rolling hour "
        "(this call asked 1 more); no model call until the window frees. "
        "Raise [budgets] calls_per_wall_hour in the cognition configuration.",
        "[cognition] alice: budget reached: calls_per_wall_hour 1 of 1 calls used in the rolling hour "
        "(this call asked 1 more); no model call until the window frees. "
        "Raise [budgets] calls_per_wall_hour in the cognition configuration.",
    ]


def test_a_daily_token_refusal_is_said_once_per_day_with_the_spend_and_the_key(
    capsys: pytest.CaptureFixture[str],
) -> None:
    # The ceiling Trial A hit: 30 000 tokens a day. Said once, not again within the 24 h, again after it.
    clock = FakeClock()
    backend = ScriptedBackend(
        lambda call: completion("x", input_tokens=10_000, output_tokens=9_000)
    )
    gateway = _gateway(backend, MemoryLedger(), clock)

    async def session() -> list[str]:
        outcomes = [await gateway.complete(ALICE, request("a", max_output_tokens=1000))]
        # 19 000 spent; the estimate (1) + 12 000 more would exceed 30 000, twice.
        outcomes.append(await gateway.complete(ALICE, request("b", max_output_tokens=12_000)))
        clock.at += 3600 * 23  # still inside the rolling 24 h: quiet
        outcomes.append(await gateway.complete(ALICE, request("b", max_output_tokens=12_000)))
        clock.at += 3600 + 1  # past 24 h since the first call and the first notice
        outcomes.append(await gateway.complete(ALICE, request("a", max_output_tokens=1000)))
        outcomes.append(await gateway.complete(ALICE, request("b", max_output_tokens=12_000)))
        return [_describe(outcome) for outcome in outcomes]

    assert run(session()) == [
        "completed:x",
        "refused:tokens_per_wall_day",
        "refused:tokens_per_wall_day",
        "completed:x",
        "refused:tokens_per_wall_day",
    ]
    said = (
        "[cognition] alice: budget reached: tokens_per_wall_day 19000 of 30000 tokens used in the "
        "rolling 24 h (this call asked 12001 more); no model call until the window frees. "
        "Raise [budgets] tokens_per_wall_day in the cognition configuration."
    )
    lines = [line for line in capsys.readouterr().err.splitlines() if "budget reached" in line]
    assert lines == [said, said]


def test_each_ceiling_of_one_seat_keeps_its_own_notice_and_its_own_window(
    capsys: pytest.CaptureFixture[str],
) -> None:
    # "Once per seat and ceiling": a seat's calls notice never silences its tokens notice, or the reverse,
    # and each is re-armed by its own window (an hour for calls, 24 h for tokens) while both are live.
    clock = FakeClock()
    backend = ScriptedBackend(lambda call: completion("x", input_tokens=5, output_tokens=5))
    gateway = _gateway(backend, MemoryLedger(), clock, BudgetPolicy(calls_per_wall_hour=2))

    def small() -> CompletionRequest:
        return request("s", max_output_tokens=10)

    def big() -> CompletionRequest:
        return request("b", max_output_tokens=30_000)  # over the 30 000-token day on its own

    async def session() -> list[str]:
        asked = [
            small(),  # t0: call 1
            big(),  # t0: tokens refused -> the tokens line
            small(),  # t0: call 2
            small(),  # t0: calls refused -> the calls line, though the tokens line was just said
        ]
        outcomes = [await gateway.complete(ALICE, call) for call in asked]
        clock.at += 1800
        outcomes.append(await gateway.complete(ALICE, small()))  # calls refused again: quiet
        clock.at += 1801  # an hour and a second after t0: the calls window rolled, the day did not
        outcomes.append(await gateway.complete(ALICE, big()))  # tokens refused: quiet for 24 h
        for _ in range(
            3
        ):  # calls 1 and 2 of the new hour, then calls refused: the calls line again
            outcomes.append(await gateway.complete(ALICE, small()))
        return [_describe(outcome) for outcome in outcomes]

    assert run(session()) == [
        "completed:x",
        "refused:tokens_per_wall_day",
        "completed:x",
        "refused:calls_per_wall_hour",
        "refused:calls_per_wall_hour",
        "refused:tokens_per_wall_day",
        "completed:x",
        "completed:x",
        "refused:calls_per_wall_hour",
    ]
    said = [
        line.split(": budget reached: ")[1].split(" ")[0]
        for line in capsys.readouterr().err.splitlines()
        if line.startswith("[cognition] alice: budget reached: ")
    ]
    assert said == ["tokens_per_wall_day", "calls_per_wall_hour", "calls_per_wall_hour"]


def test_a_world_day_refusal_is_said_once_per_seat_ceiling_and_world_day_with_its_key(
    capsys: pytest.CaptureFixture[str],
) -> None:
    # MA-3a with #716: a world-day refusal is a refusal the operator must see, as a wall one is. Its window is the
    # world day: quiet for the rest of that day however far the wall clock moves, said again in the next world day;
    # the line names the world day, the world and the `[budgets]` key. `world_time_unknown` is said once per seat.
    world = WorldInstanceId("1a2b3c4d5e6f70819293a4b5c6d7e8f9")
    clock = FakeClock()
    backend = ScriptedBackend(_answer)
    gateway = _gateway(
        backend,
        MemoryLedger(),
        clock,
        BudgetPolicy(calls_per_world_day=1, tokens_per_world_day=500),
    )
    day3, day4 = 3 * 86_400, 4 * 86_400

    async def at(world_at: int | None, text: str = "q", *, seat: EntityKey = ALICE) -> str:
        return _describe(
            await gateway.complete(seat, request(text), world_at=world_at, world_instance=world)
        )

    async def session() -> list[str]:
        out = [await at(day3 + 1), await at(day3 + 2), await at(day3 + 3)]
        clock.at += 2 * 86_400  # two wall days later, still world day 3: quiet
        out.append(await at(day3 + 4))
        out += [await at(day4 + 1), await at(day4 + 2)]  # world day 4: said again
        out += [
            await at(day3 + 5, seat=BOB),
            await at(day3 + 6, seat=BOB),
        ]  # another seat: its own line
        out += [await at(None), await at(None)]  # no instant: said once
        out.append(await at(day4 + 3, "t" * 2_000, seat=BOB))  # the tokens ceiling: its own line
        return out

    assert run(session()) == [
        "completed:q",
        "refused:calls_per_world_day",
        "refused:calls_per_world_day",
        "refused:calls_per_world_day",
        "completed:q",
        "refused:calls_per_world_day",
        "completed:q",
        "refused:calls_per_world_day",
        "refused:world_time_unknown",
        "refused:world_time_unknown",
        "refused:tokens_per_world_day",
    ]
    lines = [line for line in capsys.readouterr().err.splitlines() if "budget reached" in line]

    def calls_line(seat: str, day: int) -> str:
        return (
            f"[cognition] {seat}: budget reached: calls_per_world_day 1 of 1 calls used in world day {day} of "
            f"world {world} (this call asked 1 more); no model call until the next world day. "
            "Raise [budgets] calls_per_world_day in the cognition configuration."
        )

    assert lines[:3] == [calls_line("alice", 3), calls_line("alice", 4), calls_line("bob", 3)]
    assert lines[3].startswith("[cognition] alice: budget reached: world_time_unknown: ")
    assert "[budgets] calls_per_world_day and tokens_per_world_day" in lines[3]
    assert lines[4].startswith(
        "[cognition] bob: budget reached: tokens_per_world_day 0 of 500 tokens "
    )
    assert "Raise [budgets] tokens_per_world_day in the cognition configuration." in lines[4]
    assert len(lines) == 5


def test_the_built_in_budget_defaults_stay_the_paid_safe_ones_of_qp5_4() -> None:
    # The local example raises its own `[budgets]`; the code default must not follow it (QP5-4).
    policy = BudgetPolicy()
    assert (policy.calls_per_wall_hour, policy.tokens_per_wall_day) == (20, 30000)

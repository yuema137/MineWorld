"""MA-3a: per-seat ceilings per world day, beside the wall ceilings (`pr-ma-3-world-day-budgets.md` §3, C-a1).

The world day is `world_at // 86 400`, read only from the instant the caller passes (an Observation's or a fact's),
never from the injected wall clock. The ceilings are off by default; with them unset nothing about the gateway
changes (the parity half is the unchanged `test_budget.py`, `test_ledger_prune.py` and cassette suites). The ledger
keys a world day by (world instance, seat), survives a restart, and refuses a ledger of another schema by name.
"""

from __future__ import annotations

import asyncio
import sqlite3
from pathlib import Path
from typing import assert_never

import pytest
from memory_fixtures import alice_identity
from mineworld_sdk.wire.ids import EntityKey, WorldInstanceId
from retention_driver import built
from retention_stream import stream
from support import completion, request, run
from test_lm_summarise import scripted as summary_backend

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Message,
    Sampling,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import (
    DAY_S,
    LEDGER_SCHEMA,
    BudgetPolicy,
    Ledger,
    MemoryLedger,
    SqliteLedger,
    UnsupportedLedger,
    Window,
    WorldDay,
)
from mineworld_cognition.errors import ConfigError
from mineworld_cognition.gateway import (
    Budget,
    Completed,
    Failed,
    GateOutcome,
    ModelGateway,
    Refused,
)
from mineworld_cognition.memory.retention.assisted import Exhausted, SummaryGateway
from mineworld_cognition.memory.retention.registry import PolicyRegistry
from mineworld_cognition.memory.retention.selection import MemoryPolicyChoice, resolve
from mineworld_cognition.record import Cassette, RecordingBackend
from mineworld_cognition.summary_boundary import SummaryBoundaryGateway

ALICE = EntityKey("alice")
WORLD = WorldInstanceId("1a2b3c4d5e6f70819293a4b5c6d7e8f9")
OTHER = WorldInstanceId("ffeeddccbbaa99887766554433221100")
DAY = 86_400
D = 3  # an arbitrary world day; its instants are D * DAY … D * DAY + DAY - 1
GENEROUS_WALL = {"calls_per_wall_hour": 1_000_000, "tokens_per_wall_day": 1_000_000_000}


class FakeClock:
    """The wall clock: UTC epoch seconds, moved only by the test."""

    def __init__(self, now: int = 1_700_000_000) -> None:
        self.at = now

    def now(self) -> int:
        return self.at


def _describe(outcome: GateOutcome) -> str:
    match outcome:
        case Completed(completion=answer):
            return f"completed:{answer.text}"
        case Refused(refusal=refusal):
            return f"refused:{refusal.limit}"
        case Failed(failure=failure):
            return f"failed:{failure.reason}"
        case _:
            assert_never(outcome)


def _answer(call: CompletionRequest) -> Completion:
    return completion(call.messages[0].text)


def _policy(**ceilings: int) -> BudgetPolicy:
    return BudgetPolicy.model_validate({**GENEROUS_WALL, **ceilings})


def _gateway(
    backend: ScriptedBackend | RecordingBackend,
    ledger: Ledger,
    clock: FakeClock,
    policy: BudgetPolicy,
) -> ModelGateway:
    return ModelGateway(backend, Budget.of(policy, ledger, clock))


def test_the_third_call_of_a_world_day_is_refused_by_name_and_the_next_day_allows_it(
    tmp_path: Path,
) -> None:
    # C-a1 (i), (ii) and (iv); A-2: a ceiling of 2 refuses the third call of day D, naming the limit, what was
    # spent and the ceiling, and the refused call reaches neither the recorder nor the backend.
    clock = FakeClock()
    inner = ScriptedBackend(_answer)
    cassette = tmp_path / "day.cassette"
    recorder = RecordingBackend(inner, cassette, binding="scripted", model="none")
    gateway = _gateway(recorder, MemoryLedger(), clock, _policy(calls_per_world_day=2))

    async def session() -> list[GateOutcome]:
        outcomes: list[GateOutcome] = []
        for index, at in enumerate((D * DAY, D * DAY + 10, D * DAY + DAY - 1, (D + 1) * DAY)):
            outcomes.append(
                await gateway.complete(
                    ALICE, request(f"q{index}"), world_at=at, world_instance=WORLD
                )
            )
        await recorder.aclose()
        return outcomes

    outcomes = run(session())
    assert [_describe(each) for each in outcomes] == [
        "completed:q0",
        "completed:q1",
        "refused:calls_per_world_day",
        "completed:q3",
    ]
    refused = outcomes[2]
    assert isinstance(refused, Refused)
    assert (refused.refusal.spent, refused.refusal.asked, refused.refusal.ceiling) == (2, 1, 2)
    assert inner.calls == 3
    assert len(Cassette.load(cassette).entries) == 3


def test_tokens_per_world_day_are_reserved_before_the_call_and_charged_after_it() -> None:
    # C-a1 (iii): the pre-check reserves the estimate plus every output token the call may use, so two calls that
    # only one of fits cannot both pass while the first is in flight; the charge is the reported usage.
    release = asyncio.Event()

    class Held:
        def __init__(self) -> None:
            self.calls = 0

        async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
            self.calls += 1
            await release.wait()
            return completion("x", input_tokens=100, output_tokens=20)

        async def aclose(self) -> None:
            return None

    backend = Held()
    ledger = MemoryLedger()
    gateway = ModelGateway(
        backend, Budget.of(_policy(tokens_per_world_day=1_000), ledger, FakeClock())
    )
    at = D * DAY + 5

    async def session() -> tuple[str, str, str]:
        first = asyncio.create_task(
            gateway.complete(
                ALICE, request("a", max_output_tokens=600), world_at=at, world_instance=WORLD
            )
        )
        await asyncio.sleep(0)
        # 601 tokens held by the first call: 601 more would exceed 1 000.
        second = await gateway.complete(
            ALICE, request("b", max_output_tokens=600), world_at=at, world_instance=WORLD
        )
        release.set()
        done = await first
        # The first call was charged its reported 120 tokens, not its reservation: 601 more now fit.
        third = await gateway.complete(
            ALICE, request("c", max_output_tokens=600), world_at=at, world_instance=WORLD
        )
        return _describe(done), _describe(second), _describe(third)

    assert run(session()) == ("completed:x", "refused:tokens_per_world_day", "completed:x")
    assert backend.calls == 2
    assert ledger.world_day(ALICE, WorldDay(WORLD, D)).tokens == 240


def test_an_unknown_world_instant_is_refused_when_a_ceiling_is_set_and_ignored_when_none_is() -> (
    None
):
    # C-a1 negative: with a world-day ceiling the day is never guessed. Without one, nothing changes.
    backend = ScriptedBackend(_answer)
    clock = FakeClock()
    capped = _gateway(backend, MemoryLedger(), clock, _policy(calls_per_world_day=5))
    unset = _gateway(backend, MemoryLedger(), clock, BudgetPolicy())

    async def session() -> list[str]:
        return [
            _describe(await capped.complete(ALICE, request("no instant"))),
            _describe(await capped.complete(ALICE, request("no world"), world_at=D * DAY)),
            _describe(await capped.complete(ALICE, request("no time"), world_instance=WORLD)),
            _describe(await unset.complete(ALICE, request("unset"))),
        ]

    assert run(session()) == [
        "refused:world_time_unknown",
        "refused:world_time_unknown",
        "refused:world_time_unknown",
        "completed:unset",
    ]
    assert backend.calls == 1


def test_the_world_day_comes_from_world_at_only_whatever_the_wall_clock_does() -> None:
    # A-2's independence from wall time: one sequence of world instants, run with the wall clock standing still,
    # stepping an hour per call, and jumping two wall days per call, gives the same refusals. Its mutation (the day
    # computed from the wall clock) fails here: a standing clock would put every call in one day, a jumping one
    # every call in a day of its own.
    instants = [
        D * DAY + 1,
        D * DAY + 2,
        D * DAY + 3,
        (D + 1) * DAY,
        (D + 1) * DAY + 7,
        (D + 3) * DAY,
    ]

    def refusals(step: int) -> list[str]:
        clock = FakeClock()
        gateway = _gateway(
            ScriptedBackend(_answer), MemoryLedger(), clock, _policy(calls_per_world_day=2)
        )

        async def session() -> list[str]:
            out: list[str] = []
            for index, at in enumerate(instants):
                outcome = await gateway.complete(
                    ALICE, request(f"q{index}"), world_at=at, world_instance=WORLD
                )
                out.append(_describe(outcome))
                clock.at += step
            return out

        return run(session())

    expected = [
        "completed:q0",
        "completed:q1",
        "refused:calls_per_world_day",
        "completed:q3",
        "completed:q4",
        "completed:q5",
    ]
    assert refusals(0) == expected
    assert refusals(3_600) == expected
    assert refusals(2 * DAY_S) == expected


def test_a_world_day_is_one_world_instances_and_the_wall_windows_still_count_every_call() -> None:
    # Ledger key (world instance, seat): the same seat key in another world has its own day. The wall windows keep
    # their key (the seat) and are unchanged: a wall ceiling of 3 refuses the fourth call across both worlds.
    backend = ScriptedBackend(_answer)
    policy = BudgetPolicy(calls_per_wall_hour=3, calls_per_world_day=2)
    gateway = _gateway(backend, MemoryLedger(), FakeClock(), policy)
    at = D * DAY

    async def session() -> list[str]:
        calls = [(WORLD, "a"), (WORLD, "b"), (OTHER, "c"), (OTHER, "d")]
        return [
            _describe(
                await gateway.complete(ALICE, request(text), world_at=at, world_instance=world)
            )
            for world, text in calls
        ]

    assert run(session()) == [
        "completed:a",
        "completed:b",
        "completed:c",
        "refused:calls_per_wall_hour",  # the wall pre-check runs first, and counts both worlds
    ]


def test_summary_calls_count_toward_the_seats_world_day_ceiling() -> None:
    # Q-MA3a-3: a consult and an assisted pass's summaries share the seat's world-day ceiling. The pass's own
    # allowance (3 calls) is not what stops it: the second summary of day D is refused `calls_per_world_day`.
    backend = ScriptedBackend(_answer)
    gateway = _gateway(backend, MemoryLedger(), FakeClock(), _policy(calls_per_world_day=2))
    summaries = SummaryGateway(
        gateway.sharing(SummaryBoundaryGateway),
        ALICE,
        calls_left=3,
        world_at=D * DAY + 100,
        world_instance=WORLD,
    )

    def summarize(text: str) -> CompletionRequest:
        return CompletionRequest(
            purpose="summarize",
            messages=(Message(role="user", text=text),),
            sampling=Sampling(temperature_milli=0, max_output_tokens=32, seed=1),
        )

    async def session() -> list[str]:
        consult = await gateway.complete(
            ALICE, request("consult"), world_at=D * DAY + 50, world_instance=WORLD
        )
        out = [_describe(consult)]
        for text in ("s1", "s2"):
            outcome = await summaries.complete(summarize(text))
            out.append("exhausted" if isinstance(outcome, Exhausted) else _describe(outcome))
        return out

    assert run(session()) == ["completed:consult", "completed:s1", "refused:calls_per_world_day"]
    assert backend.calls == 2


def test_the_world_day_spend_survives_a_restart(tmp_path: Path) -> None:
    # The SQLite ledger keeps the world day: two calls, the ledger closed and reopened, and the third refused.
    path = tmp_path / "state" / "budget.sqlite"
    clock = FakeClock()
    policy = _policy(calls_per_world_day=2)
    ledger = SqliteLedger(path)
    gateway = _gateway(ScriptedBackend(_answer), ledger, clock, policy)

    async def two() -> None:
        for index in range(2):
            outcome = await gateway.complete(
                ALICE, request(f"q{index}"), world_at=D * DAY + index, world_instance=WORLD
            )
            assert isinstance(outcome, Completed)

    run(two())
    ledger.close()
    reopened = SqliteLedger(path)
    try:
        restarted = _gateway(ScriptedBackend(_answer), reopened, clock, policy)
        third = run(
            restarted.complete(ALICE, request("third"), world_at=D * DAY + 9, world_instance=WORLD)
        )
        next_day = run(
            restarted.complete(ALICE, request("next"), world_at=(D + 1) * DAY, world_instance=WORLD)
        )
    finally:
        reopened.close()
    assert _describe(third) == "refused:calls_per_world_day"
    assert _describe(next_day) == "completed:next"


def test_a_current_world_days_rows_outlive_the_wall_pruning(tmp_path: Path) -> None:
    # A world day can last many wall days (a paused or slow world). Pruning by wall age alone would forget the
    # current day's spend and let the seat spend it again; the rows of the newest charged day are kept.
    ledger = SqliteLedger(tmp_path / "ledger.sqlite")
    try:
        today = WorldDay(WORLD, D)
        ledger.charge(ALICE, 0, calls=1, tokens=10, estimated=False, day=WorldDay(WORLD, D - 1))
        ledger.charge(ALICE, 10, calls=1, tokens=10, estimated=False, day=today)
        ledger.charge(ALICE, 20, calls=1, tokens=10, estimated=False)
        ledger.charge(ALICE, 5 * DAY_S, calls=1, tokens=7, estimated=False, day=today)
        assert ledger.world_day(ALICE, today).calls == 2
        assert (
            ledger.world_day(ALICE, WorldDay(WORLD, D - 1)).calls == 0
        )  # an old day's old rows go
        assert ledger.window(ALICE, 5 * DAY_S, DAY_S).calls == 1  # the wall windows are unchanged
    finally:
        ledger.close()


def _old_ledger(path: Path, rows: int = 1) -> bytes:
    """A ledger as code before MA-3a wrote it (schema 1: the table without world columns, `user_version` 0)."""
    old = sqlite3.connect(path)
    old.execute(
        "CREATE TABLE budget_ledger (seat TEXT NOT NULL, at INTEGER NOT NULL, calls INTEGER NOT NULL, "
        "tokens INTEGER NOT NULL, estimated INTEGER NOT NULL)"
    )
    for at in range(rows):
        old.execute("INSERT INTO budget_ledger VALUES ('alice', ?, 1, 10, 0)", (at,))
    old.commit()
    old.close()
    return path.read_bytes()


def test_a_schema_1_ledger_is_set_aside_loudly_and_a_second_start_does_nothing(
    tmp_path: Path,
) -> None:
    # Red team 691 D-2, Q-MA3a-4 as ruled: recreated, never migrated, loudly. The old file is renamed to
    # `<ledger>.schema1`, byte for byte, never deleted; an empty schema-2 ledger takes its place; one line names both
    # files and says the current wall windows' spend was reset once. Starting again reports nothing and keeps the
    # new ledger's spend.
    path = tmp_path / "budget.sqlite"
    before = _old_ledger(path)
    lines: list[str] = []
    first = SqliteLedger(path, report=lines.append)
    try:
        assert first.window(ALICE, 10, DAY_S) == Window(0, 0)
        first.charge(ALICE, 10, calls=1, tokens=5, estimated=False)
    finally:
        first.close()
    aside = tmp_path / "budget.sqlite.schema1"
    assert aside.read_bytes() == before
    (line,) = lines
    assert str(path) in line and str(aside) in line
    assert "reset, once, by this upgrade" in line
    connection = sqlite3.connect(path)
    try:
        assert connection.execute("PRAGMA user_version").fetchone()[0] == LEDGER_SCHEMA
    finally:
        connection.close()

    again: list[str] = []
    second = SqliteLedger(path, report=again.append)
    try:
        assert second.window(ALICE, 10, DAY_S) == Window(1, 5)
    finally:
        second.close()
    assert again == []
    assert sorted(each.name for each in tmp_path.iterdir()) == [
        "budget.sqlite",
        "budget.sqlite.schema1",
    ]


def test_an_earlier_set_aside_file_is_never_overwritten(tmp_path: Path) -> None:
    # When `<ledger>.schema1` exists already (say, a ledger restored from a backup and upgraded twice), the next old
    # ledger takes the first free `<ledger>.schema1.<n>`; nothing is overwritten and nothing is refused.
    path = tmp_path / "budget.sqlite"
    earlier = tmp_path / "budget.sqlite.schema1"
    earlier.write_bytes(b"an earlier upgrade's file")
    (tmp_path / "budget.sqlite.schema1.2").write_bytes(b"and another")
    before = _old_ledger(path, rows=3)
    lines: list[str] = []
    SqliteLedger(path, report=lines.append).close()
    assert earlier.read_bytes() == b"an earlier upgrade's file"
    assert (tmp_path / "budget.sqlite.schema1.3").read_bytes() == before
    assert "budget.sqlite.schema1.3" in lines[0]


def test_a_ledger_of_a_newer_schema_is_refused_by_name_and_left_untouched(tmp_path: Path) -> None:
    # Only schema 1 is recreated from. A newer version's ledger is refused (`UnsupportedLedger`, a `ConfigError`)
    # and left as it is, so a downgrade never discards a newer ledger.
    path = tmp_path / "budget.sqlite"
    newer = sqlite3.connect(path)
    newer.execute("CREATE TABLE budget_ledger (anything TEXT)")
    newer.execute(f"PRAGMA user_version = {LEDGER_SCHEMA + 1}")
    newer.commit()
    newer.close()
    before = path.read_bytes()
    try:
        SqliteLedger(path, report=lambda line: None)
    except UnsupportedLedger as refused:
        assert isinstance(refused, ConfigError)
        assert str(path) in str(refused)
        assert f"schema {LEDGER_SCHEMA + 1}" in str(refused)
    else:
        raise AssertionError("a newer ledger was opened")
    assert path.read_bytes() == before
    assert [each.name for each in tmp_path.iterdir()] == ["budget.sqlite"]


def _summary_rows(
    calls_per_world_day: int | None, tmp_path: Path
) -> list[tuple[str | None, int | None, int]]:
    """A 12-day stream absorbed by an `lm-summarise` seat whose gateway charges a SQLite ledger: every row of it."""
    path = tmp_path / f"summaries-{calls_per_world_day}.sqlite"
    ceilings = {} if calls_per_world_day is None else {"calls_per_world_day": calls_per_world_day}
    ledger = SqliteLedger(path)
    try:
        gateway = ModelGateway(
            summary_backend(), Budget.of(_policy(**ceilings), ledger, FakeClock())
        )
        choice = MemoryPolicyChoice.model_validate(
            {"policy": "lm-summarise", "parameters": {"calls_per_sim_day": 24}}
        )
        built(
            list(stream(11, 12)),
            resolve(choice, PolicyRegistry.installed(), gateway),
            256,
        )
    finally:
        ledger.close()
    connection = sqlite3.connect(path)
    try:
        return connection.execute(
            "SELECT world_instance, world_day, calls FROM budget_ledger ORDER BY rowid"
        ).fetchall()
    finally:
        connection.close()


def test_an_assisted_pass_charges_its_world_day_and_is_capped_by_it(tmp_path: Path) -> None:
    # Q-MA3a-3 through the real retention host: each summary call is charged in the world day of its pass (the
    # pass's `now`, fixed by the triggering fact) and the home's world instance, and a ceiling of 1 leaves at most
    # one call per world day. Its mutation (the host builds the pass's gateway without the world instant) charges
    # nothing at all: every summary is refused `world_time_unknown`.
    free = _summary_rows(None, tmp_path)
    capped = _summary_rows(1, tmp_path)
    instance = str(alice_identity().world_instance)
    assert free and capped
    assert {row[0] for row in free + capped} == {instance}
    assert all(row[1] is not None for row in free + capped)

    def per_day(rows: list[tuple[str | None, int | None, int]]) -> dict[int | None, int]:
        days: dict[int | None, int] = {}
        for _, day, calls in rows:
            days[day] = days.get(day, 0) + calls
        return days

    assert max(per_day(free).values()) > 1  # without the ceiling some pass asks more than once
    assert set(per_day(capped).values()) == {1}
    assert len(per_day(capped)) >= 2


@pytest.mark.parametrize(
    ("limit", "ceiling"), [("calls_per_world_day", 1), ("tokens_per_world_day", 100)]
)
def test_the_world_day_boundary_is_at_86_400_world_seconds_for_both_ceilings(
    limit: str, ceiling: int
) -> None:
    # Coordinator's mutation on #691 (`WORLD_DAY_S = 86400 * 2`): the day boundary itself is pinned. World second
    # 86 399 is the last of day 0 and 86 400 the first of day 1, so with a ceiling of 1 (one call, or room for one
    # call's tokens) both are allowed, each charged to its own day, and a third at 86 401 is refused on day 1.
    def outcomes(**ceiling: int) -> tuple[list[str], MemoryLedger]:
        ledger = MemoryLedger()
        backend = ScriptedBackend(
            lambda call: completion(call.messages[0].text, input_tokens=40, output_tokens=40)
        )
        gateway = _gateway(backend, ledger, FakeClock(), _policy(**ceiling))

        async def session() -> list[str]:
            return [
                _describe(
                    await gateway.complete(
                        ALICE, request(f"t{at}"), world_at=at, world_instance=WORLD
                    )
                )
                for at in (86_399, 86_400, 86_401)
            ]

        return run(session()), ledger

    # `request` reserves its estimated input (a few tokens) plus 64 output tokens, and each answer is charged 80:
    # a ceiling of 100 tokens admits a day's first call and refuses its second.
    described, ledger = outcomes(**{limit: ceiling})
    assert described == ["completed:t86399", "completed:t86400", f"refused:{limit}"]
    assert ledger.world_day(ALICE, WorldDay(WORLD, 0)).calls == 1
    assert ledger.world_day(ALICE, WorldDay(WORLD, 1)).calls == 1

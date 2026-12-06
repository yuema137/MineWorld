"""Cognition budgets: cost ceilings keyed on wall time, decided before any call (ARC-57; D-P5-8).

Per seat, two rolling windows: calls per wall hour and tokens per wall day. Per process: a limit on calls
in flight, and a timeout per call (applied by the gateway). Every wall window reads only `Clock.now()`, the
wall clock in UTC epoch seconds (P5-3). The context bound, which is on simulated time, is memory's and
context assembly's (P4, P6), not this module's.

Beside them, optional and off by default, two ceilings per seat of one world instance and **world day**
(`pr-ma-3-world-day-budgets.md` §3; ARC-57 dated note 2026-12-06): calls and tokens per `world_at // 86 400`,
a calendar bucket. They read only the world instant the caller passes, which comes from an Observation or a
perceived fact; nothing here reads a host clock or a time scale to find it.
"""

from __future__ import annotations

import asyncio
import sqlite3
import sys
import time
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path
from typing import Annotated, Literal, Protocol

from mineworld_sdk.wire.ids import EntityKey, WorldInstanceId
from pydantic import BaseModel, ConfigDict, Field

from mineworld_cognition.backend.model import CompletionRequest, estimate_tokens
from mineworld_cognition.errors import ConfigError

HOUR_S = 3600
DAY_S = 86400
KEEP_S = 2 * DAY_S
"""How far back `SqliteLedger` keeps rows: twice the longest window (wall time, QFGb-9)."""
WORLD_DAY_S = 86400
"""One world day in world seconds: the day memory uses (`compress/summarize.py` `DAY_S`)."""
LEDGER_SCHEMA = 2
"""`SqliteLedger`'s schema, in SQLite's `user_version`. 2 adds the world instance and the world day (MA-3a). A
ledger of schema 1 (written before MA-3a: the table, and `user_version` 0) is set aside and recreated, never
migrated; a ledger of any other schema is refused by name."""
OLD_SCHEMA = 1
"""The one older schema a ledger is recreated from (`set_aside`)."""


class Clock(Protocol):
    def now(self) -> int:
        """Wall time, UTC epoch seconds."""
        ...


class SystemClock:
    def now(self) -> int:
        return int(time.time())


class BudgetPolicy(BaseModel):
    """The ceilings (QP5-4's defaults: `ARCHITECTURE.md` §9.1's numbers, re-keyed on wall time)."""

    model_config = ConfigDict(strict=True, frozen=True, extra="forbid")

    calls_per_wall_hour: Annotated[
        int,
        Field(
            ge=1,
            description=(
                "The most model calls one person's seat may make in any rolling hour of real time. "
                "Real time is wall-clock seconds, not simulated days."
            ),
        ),
    ] = 20
    tokens_per_wall_day: Annotated[
        int,
        Field(
            ge=1,
            description=("The most tokens one seat may use in any rolling 24 hours of real time."),
        ),
    ] = 30000
    max_in_flight: Annotated[
        int,
        Field(
            ge=1,
            description="The most model calls that may run at the same time in this process.",
        ),
    ] = 2
    call_timeout_s: Annotated[
        int,
        Field(
            ge=1,
            description=(
                "Seconds to wait for one model call, its wait for an in-flight slot included, "
                "before it is abandoned."
            ),
        ),
    ] = 20
    calls_per_world_day: Annotated[
        int | None,
        Field(
            ge=1,
            description=(
                "The most model calls one person's seat may make in one day of the world's own calendar "
                "(world seconds divided by 86 400), whatever the time scale or the wall clock. Unset, the "
                "default, means no such ceiling. Summary calls of `lm-summarise` count too."
            ),
        ),
    ] = None
    tokens_per_world_day: Annotated[
        int | None,
        Field(
            ge=1,
            description=(
                "The most tokens one seat may use in one day of the world's own calendar. Unset, the "
                "default, means no such ceiling."
            ),
        ),
    ] = None

    def per_world_day(self) -> bool:
        """Whether a world-day ceiling is set: only then does a call need its world instant."""
        return self.calls_per_world_day is not None or self.tokens_per_world_day is not None


Limit = Literal[
    "calls_per_wall_hour",
    "tokens_per_wall_day",
    "calls_per_world_day",
    "tokens_per_world_day",
    "world_time_unknown",
]
"""Which ceiling refused a call. `world_time_unknown`: a world-day ceiling is set and the caller passed no world
instant (or no world instance), so the day cannot be known and is never guessed; its `spent` and `ceiling` are 0."""


@dataclass(frozen=True)
class BudgetRefusal:
    """Why a call was not made: which ceiling, what was already spent in its window, and the ceiling."""

    limit: Limit
    spent: int
    asked: int
    ceiling: int


WINDOW_S: dict[Limit, int] = {"calls_per_wall_hour": HOUR_S, "tokens_per_wall_day": DAY_S}
WINDOW_NAME: dict[Limit, str] = {
    "calls_per_wall_hour": "rolling hour",
    "tokens_per_wall_day": "rolling 24 h",
}


def refusal_notice(seat: EntityKey, refusal: BudgetRefusal) -> str:
    """The stderr line a budget refusal prints: which ceiling, what is spent, and the key that raises it."""
    unit = "calls" if refusal.limit == "calls_per_wall_hour" else "tokens"
    return (
        f"[cognition] {seat}: budget reached: {refusal.limit} {refusal.spent} of {refusal.ceiling} {unit} "
        f"used in the {WINDOW_NAME[refusal.limit]} (this call asked {refusal.asked} more); no model call "
        f"until the window frees. Raise [budgets] {refusal.limit} in the cognition configuration."
    )


def world_day_notice(seat: EntityKey, refusal: BudgetRefusal, day: WorldDay | None) -> str:
    """The stderr line a world-day refusal prints (MA-3a): which ceiling, what is spent in which world day, and the
    `[budgets]` key that raises it; for `world_time_unknown`, why no day could be known and which keys to unset."""
    if refusal.limit == "world_time_unknown" or day is None:
        return (
            f"[cognition] {seat}: budget reached: world_time_unknown: a world-day ceiling is set and this call "
            "carries no world instant, so its world day cannot be known; no model call for it. Unset [budgets] "
            "calls_per_world_day and tokens_per_world_day in the cognition configuration, or pass the instant."
        )
    unit = "calls" if refusal.limit == "calls_per_world_day" else "tokens"
    return (
        f"[cognition] {seat}: budget reached: {refusal.limit} {refusal.spent} of {refusal.ceiling} {unit} "
        f"used in world day {day.day} of world {day.instance} (this call asked {refusal.asked} more); no model "
        f"call until the next world day. Raise [budgets] {refusal.limit} in the cognition configuration."
    )


class RefusalNotices:
    """Says a refusal once per seat and ceiling per window: the first refusal prints, and the next one
    prints again only after that ceiling's window has passed since. A wall ceiling's window is wall time; a
    world-day ceiling's is its world day (`due_in`), so it prints again only in another world day, and
    `world_time_unknown` prints once per seat."""

    def __init__(self) -> None:
        self._said: dict[tuple[EntityKey, Limit], int] = {}
        self._said_in: dict[tuple[EntityKey, Limit], WorldDay | None] = {}

    def due_in(self, seat: EntityKey, limit: Limit, day: WorldDay | None) -> bool:
        key = (seat, limit)
        if key in self._said_in and self._said_in[key] == day:
            return False
        self._said_in[key] = day
        return True

    def due(self, seat: EntityKey, limit: Limit, now: int) -> bool:
        said = self._said.get((seat, limit))
        if said is not None and now - said < WINDOW_S[limit]:
            return False
        self._said[(seat, limit)] = now
        return True


@dataclass(frozen=True)
class Window:
    calls: int
    tokens: int


@dataclass(frozen=True)
class WorldDay:
    """One world day of one world instance: the bucket of the world-day ceilings. Seats of different worlds never
    share one, even under the same seat key."""

    instance: WorldInstanceId
    day: int

    @staticmethod
    def of(instance: WorldInstanceId | None, world_at: int | None) -> WorldDay | None:
        """The day of the world instant `world_at` (`world_at // 86 400`), or None when either is unknown."""
        if instance is None or world_at is None:
            return None
        return WorldDay(instance, world_at // WORLD_DAY_S)


class Ledger(Protocol):
    """What each seat spent, and when: wall seconds, and the world day when the caller knew it."""

    def window(self, seat: EntityKey, now: int, seconds: int) -> Window:
        """The sums of every charge made after `now - seconds` (wall time; every world instance together)."""
        ...

    def world_day(self, seat: EntityKey, day: WorldDay) -> Window:
        """The sums of every charge of `seat` dated in `day` of its world instance."""
        ...

    def charge(
        self,
        seat: EntityKey,
        at: int,
        *,
        calls: int,
        tokens: int,
        estimated: bool,
        day: WorldDay | None = None,
    ) -> None: ...

    def close(self) -> None: ...


@dataclass(frozen=True)
class _Charge:
    seat: EntityKey
    at: int
    calls: int
    tokens: int
    estimated: bool
    day: WorldDay | None


class MemoryLedger:
    """For tests: forgets everything when the process ends."""

    def __init__(self) -> None:
        self._charges: list[_Charge] = []

    def window(self, seat: EntityKey, now: int, seconds: int) -> Window:
        inside = [c for c in self._charges if c.seat == seat and c.at > now - seconds]
        return Window(sum(c.calls for c in inside), sum(c.tokens for c in inside))

    def world_day(self, seat: EntityKey, day: WorldDay) -> Window:
        inside = [c for c in self._charges if c.seat == seat and c.day == day]
        return Window(sum(c.calls for c in inside), sum(c.tokens for c in inside))

    def charge(
        self,
        seat: EntityKey,
        at: int,
        *,
        calls: int,
        tokens: int,
        estimated: bool,
        day: WorldDay | None = None,
    ) -> None:
        self._charges.append(_Charge(seat, at, calls, tokens, estimated, day))

    def close(self) -> None:
        return None


class UnsupportedLedger(ConfigError):
    """The ledger file has a schema this code neither keeps nor recreates from (a newer version's, or a file that is
    not a ledger of schema 1). It is left untouched."""

    def __init__(self, path: Path, found: int) -> None:
        super().__init__(
            f"budgets.ledger: {path} is a budget ledger of schema {found}, and this code keeps schema "
            f"{LEDGER_SCHEMA} and recreates only from schema {OLD_SCHEMA}; it is left untouched"
        )
        self.path = path
        self.found = found


type Report = Callable[[str], None]
"""Where `SqliteLedger` tells the operator it set an old ledger aside: one line, standard error by default."""


def _to_stderr(line: str) -> None:
    print(line, file=sys.stderr, flush=True)


class SqliteLedger:
    """Durable across restarts (R-P5-5), at a path the operator configures — never in a world save.

    A row is one charge: the seat, its wall instant, and the world instance and world day when the caller passed
    them (both NULL otherwise). Wall windows read every row of the seat; a world-day window reads only the rows of
    its (world instance, seat, day). Schema `LEDGER_SCHEMA`.

    A ledger of schema 1 (before MA-3a) is recreated, never migrated, and loudly (QS-MA3a-4 as ruled; red team
    691 D-2): it is renamed aside (`set_aside`), never deleted, an empty ledger of schema 2 is created at `path`,
    and `report` gets one line naming both files and saying that the spend of the current wall windows was reset,
    once, by the upgrade. Any other schema is refused by name (`UnsupportedLedger`)."""

    def __init__(self, path: Path, *, report: Report = _to_stderr) -> None:
        path.parent.mkdir(parents=True, exist_ok=True)
        if _schema_of(path) == OLD_SCHEMA:
            aside = set_aside(path)
            report(
                f"[cognition] budgets.ledger: {path} was a budget ledger of schema {OLD_SCHEMA}; it is kept, "
                f"renamed to {aside}, and an empty ledger of schema {LEDGER_SCHEMA} replaces it. The spend "
                "history of the current wall windows was reset, once, by this upgrade."
            )
        self._connection = sqlite3.connect(path)
        try:
            _open_schema(self._connection, path)
        except BaseException:
            self._connection.close()
            raise

    def window(self, seat: EntityKey, now: int, seconds: int) -> Window:
        row: tuple[int, int] = self._connection.execute(
            "SELECT COALESCE(SUM(calls), 0), COALESCE(SUM(tokens), 0) FROM budget_ledger "
            "WHERE seat = ? AND at > ?",
            (seat, now - seconds),
        ).fetchone()
        return Window(row[0], row[1])

    def world_day(self, seat: EntityKey, day: WorldDay) -> Window:
        row: tuple[int, int] = self._connection.execute(
            "SELECT COALESCE(SUM(calls), 0), COALESCE(SUM(tokens), 0) FROM budget_ledger "
            "WHERE world_instance = ? AND seat = ? AND world_day = ?",
            (day.instance, seat, day.day),
        ).fetchone()
        return Window(row[0], row[1])

    def charge(
        self,
        seat: EntityKey,
        at: int,
        *,
        calls: int,
        tokens: int,
        estimated: bool,
        day: WorldDay | None = None,
    ) -> None:
        """Records a charge, and in the same commit forgets every row older than `KEEP_S` before it, unless the row
        is in the newest world day charged for its (world instance, seat): no wall window reads further back than a
        day, and a world-day window only matters while its day is current, so no window's sum changes, and the
        ledger stops growing (pr-fg-b §5.12; G9). The margin of a second day tolerates a wall clock stepped back.
        A world day can last many wall days (a paused or slow world), which is why its rows are kept by day."""
        self._connection.execute(
            "INSERT INTO budget_ledger "
            "(seat, at, calls, tokens, estimated, world_instance, world_day) "
            "VALUES (?, ?, ?, ?, ?, ?, ?)",
            (
                seat,
                at,
                calls,
                tokens,
                int(estimated),
                None if day is None else day.instance,
                None if day is None else day.day,
            ),
        )
        self._connection.execute(
            "DELETE FROM budget_ledger WHERE at < ? AND (world_day IS NULL OR world_day < ("
            "SELECT MAX(newer.world_day) FROM budget_ledger AS newer "
            "WHERE newer.world_instance = budget_ledger.world_instance "
            "AND newer.seat = budget_ledger.seat))",
            (at - KEEP_S,),
        )
        self._connection.commit()

    def close(self) -> None:
        """Closes the connection, which Windows requires before the file is moved or deleted."""
        self._connection.close()


def _schema_of(path: Path) -> int | None:
    """The schema of an existing ledger file: its `user_version`, or `OLD_SCHEMA` for the table with version 0;
    None for a missing or empty file. Opens the file read-only and creates nothing."""
    if not path.exists() or path.stat().st_size == 0:
        return None
    connection = sqlite3.connect(f"{path.resolve().as_uri()}?mode=ro", uri=True)
    try:
        version: int = connection.execute("PRAGMA user_version").fetchone()[0]
        table = connection.execute(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'budget_ledger'"
        ).fetchone()
    finally:
        connection.close()
    if version == 0:
        return OLD_SCHEMA if table is not None else None
    return version


def set_aside(path: Path) -> Path:
    """Renames an old ledger to `<ledger>.schema1`, or, when that name is taken (an earlier upgrade's file is never
    overwritten), to the first free `<ledger>.schema1.<n>`, n = 2, 3, …. Returns the new name."""
    aside = path.with_name(f"{path.name}.schema{OLD_SCHEMA}")
    number = 2
    while aside.exists():
        aside = path.with_name(f"{path.name}.schema{OLD_SCHEMA}.{number}")
        number += 1
    path.rename(aside)
    return aside


def _open_schema(connection: sqlite3.Connection, path: Path) -> None:
    """Creates the table in an empty file, accepts one of `LEDGER_SCHEMA`, and refuses anything else by name."""
    version: int = connection.execute("PRAGMA user_version").fetchone()[0]
    table = connection.execute(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'budget_ledger'"
    ).fetchone()
    if table is not None or version != 0:
        if version != LEDGER_SCHEMA:
            raise UnsupportedLedger(path, version)
        return
    connection.execute(
        "CREATE TABLE budget_ledger ("
        "seat TEXT NOT NULL, at INTEGER NOT NULL, calls INTEGER NOT NULL, "
        "tokens INTEGER NOT NULL, estimated INTEGER NOT NULL, "
        "world_instance TEXT, world_day INTEGER)"
    )
    connection.execute(
        "CREATE INDEX budget_ledger_world_day ON budget_ledger (world_instance, seat, world_day)"
    )
    connection.execute(f"PRAGMA user_version = {LEDGER_SCHEMA}")
    connection.commit()


def reservation(request: CompletionRequest) -> int:
    """The tokens a call may cost at most: its estimated input plus every output token it may use."""
    asked = "".join(message.text for message in request.messages)
    return estimate_tokens(asked) + request.sampling.max_output_tokens


class Reservations:
    """Calls admitted but not yet charged, so two concurrent calls cannot both pass a pre-check that
    only one of them fits."""

    def __init__(self) -> None:
        self._held: dict[EntityKey, Window] = {}
        self._held_days: dict[tuple[EntityKey, WorldDay], Window] = {}

    def held(self, seat: EntityKey) -> Window:
        return self._held.get(seat, Window(0, 0))

    def held_in(self, seat: EntityKey, day: WorldDay) -> Window:
        return self._held_days.get((seat, day), Window(0, 0))

    def hold(self, seat: EntityKey, tokens: int, day: WorldDay | None = None) -> None:
        current = self.held(seat)
        self._held[seat] = Window(current.calls + 1, current.tokens + tokens)
        if day is not None:
            within = self.held_in(seat, day)
            self._held_days[(seat, day)] = Window(within.calls + 1, within.tokens + tokens)

    def release(self, seat: EntityKey, tokens: int, day: WorldDay | None = None) -> None:
        current = self.held(seat)
        self._held[seat] = Window(current.calls - 1, current.tokens - tokens)
        if day is not None:
            within = self.held_in(seat, day)
            left = Window(within.calls - 1, within.tokens - tokens)
            if left == Window(0, 0):
                del self._held_days[(seat, day)]
            else:
                self._held_days[(seat, day)] = left


def precheck(
    policy: BudgetPolicy,
    ledger: Ledger,
    reservations: Reservations,
    seat: EntityKey,
    now: int,
    tokens: int,
) -> BudgetRefusal | None:
    """Refuses when one more call, or `tokens` more tokens, would exceed a wall ceiling."""
    held = reservations.held(seat)
    hour = ledger.window(seat, now, HOUR_S)
    spent_calls = hour.calls + held.calls
    if spent_calls + 1 > policy.calls_per_wall_hour:
        return BudgetRefusal("calls_per_wall_hour", spent_calls, 1, policy.calls_per_wall_hour)
    day = ledger.window(seat, now, DAY_S)
    spent_tokens = day.tokens + held.tokens
    if spent_tokens + tokens > policy.tokens_per_wall_day:
        return BudgetRefusal(
            "tokens_per_wall_day", spent_tokens, tokens, policy.tokens_per_wall_day
        )
    return None


def precheck_world_day(
    policy: BudgetPolicy,
    ledger: Ledger,
    reservations: Reservations,
    seat: EntityKey,
    day: WorldDay | None,
    tokens: int,
) -> BudgetRefusal | None:
    """Refuses when one more call, or `tokens` more tokens, would exceed a world-day ceiling of `day`. With no
    world-day ceiling set it reads nothing and refuses nothing; with one set and `day` unknown it refuses
    `world_time_unknown` rather than guess the day."""
    if not policy.per_world_day():
        return None
    calls_ceiling = policy.calls_per_world_day
    tokens_ceiling = policy.tokens_per_world_day
    if day is None:
        return BudgetRefusal("world_time_unknown", 0, 1, 0)
    held = reservations.held_in(seat, day)
    spent = ledger.world_day(seat, day)
    spent_calls = spent.calls + held.calls
    if calls_ceiling is not None and spent_calls + 1 > calls_ceiling:
        return BudgetRefusal("calls_per_world_day", spent_calls, 1, calls_ceiling)
    spent_tokens = spent.tokens + held.tokens
    if tokens_ceiling is not None and spent_tokens + tokens > tokens_ceiling:
        return BudgetRefusal("tokens_per_world_day", spent_tokens, tokens, tokens_ceiling)
    return None


class InFlightLimiter:
    """At most `limit` calls in flight in this process, admitted in arrival order (asyncio's semaphore
    wakes its waiters first in, first out)."""

    def __init__(self, limit: int) -> None:
        self._semaphore = asyncio.Semaphore(limit)

    async def __aenter__(self) -> None:
        await self._semaphore.acquire()

    async def __aexit__(self, *_: object) -> None:
        self._semaphore.release()

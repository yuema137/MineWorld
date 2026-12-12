"""The one way to a model: budget gate → recorder → backend, for one tier binding (§5.3; ARC-57).

`ModelGateway.complete(seat, request, *, world_at=…, world_instance=…)`:

1. key material: `canonical_json(request)` — a float raises `KeyMaterialError` (a bug, raised);
2. budget pre-check against the seat's wall-time windows — over a ceiling, `Refused`, and nothing below
   runs (P5-2); the first refusal of a seat and ceiling in its window prints one stderr line naming the
   ceiling, the spend and the `[budgets]` key that raises it (`budget.refusal_notice`);
2b. world-day pre-check, only when a world-day ceiling is set: against the seat's spend in the world day of
   `world_at` (`world_at // 86 400`) of `world_instance`, both from the caller's Observation or fact; either
   unknown is `Refused` as `world_time_unknown`, never guessed (MA-3a; ARC-57 dated note 2026-12-06). Its
   refusal prints like a wall one, once per seat and ceiling per world day (`budget.world_day_notice`);
3. the timeout starts: the smaller of `call_timeout_s` and the caller's `timeout_s`, around both the slot
   and the backend, so a call still queued when it ends never reaches the backend and costs nothing;
4. an in-flight slot (process-wide, first in first out); the bound is checked again once the slot is held;
5. the backend (a replay, a recorder around a live backend, a live backend, or a scripted one); a cassette
   miss raises `CassetteMiss`, which is never an outcome;
6. the charge, dated when the call reached the backend, and in the caller's world day when known: one call, and the reported usage (or the estimate,
   flagged); a failure, a timeout or a cancellation charges the call and no tokens. A cancellation is
   charged, then raised. A call the backend had to send twice (`requests == 2`: the server refused the output
   schema and the call went again without it, §11.13 item 4) is charged as two calls.

Every exit releases the reservation and the slot it took (ARC-57 dated note 2026-11-27).

`Router.for_tier(tier)` gives the gateway bound to a tier, or None: "no model for this purpose", and
the controller falls back (P6).
"""

from __future__ import annotations

import asyncio
import sys
from collections.abc import Awaitable, Callable, Mapping
from dataclasses import dataclass
from typing import Literal

from mineworld_sdk.wire.ids import EntityKey, WorldInstanceId

from mineworld_cognition.backend.canonical import canonical_json
from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    ModelBackend,
)
from mineworld_cognition.budget import (
    BudgetPolicy,
    BudgetRefusal,
    Clock,
    InFlightLimiter,
    Ledger,
    RefusalNotices,
    Reservations,
    WorldDay,
    precheck,
    precheck_world_day,
    refusal_notice,
    reservation,
    world_day_notice,
)

Tier = Literal["ordinary_decision", "social", "major_decision", "summarize"]
"""What a model is asked for (`ARCHITECTURE.md` §9.1). `routine` is never a tier: it is deterministic
policy (I-15)."""

TIERS: tuple[Tier, ...] = ("ordinary_decision", "social", "major_decision", "summarize")


@dataclass(frozen=True)
class Completed:
    completion: Completion


@dataclass(frozen=True)
class Refused:
    refusal: BudgetRefusal


@dataclass(frozen=True)
class Failed:
    failure: BackendFailure


GateOutcome = Completed | Refused | Failed

WALL_LIMITS = frozenset({"calls_per_wall_hour", "tokens_per_wall_day"})
"""The ceilings on the operator's wall clock: in lockstep they wait instead of refusing (§4.4 rule 2)."""


@dataclass(frozen=True)
class Lockstep:
    """How a gateway behaves under `run --cognition` (`pr-ma-3-world-day-budgets.md` §4.4): wall time never changes a
    decision. A wall-ceiling refusal waits `wall_wait_s` and asks again, for as long as it takes; a failed call (a
    transport failure, a timeout) is sent again, as the identical request, after `backoff_s`, up to `attempts` calls,
    and then raises `ModelUnavailable`. A world-day refusal is returned as always: it is a function of world days."""

    attempts: int
    sleep: Callable[[float], Awaitable[None]]
    backoff_s: float = 1.0
    wall_wait_s: float = 30.0


class ModelUnavailable(Exception):
    """In lockstep, a model call that failed on every attempt: the run stops (`fatal`) and resumes later, rather
    than let a wall-time accident decide what the seat does (Q-MA3b-2)."""

    def __init__(self, seat: EntityKey, attempts: int, reason: str) -> None:
        super().__init__(f"seat {seat}: the model failed {attempts} times; the last: {reason}")
        self.seat = seat


@dataclass(frozen=True)
class Budget:
    """What every gateway of one process shares: the ceilings, the ledger, the in-flight limit, the
    admitted-but-uncharged reservations, the wall clock, and — under `run --cognition` only — the lockstep rule."""

    policy: BudgetPolicy
    ledger: Ledger
    clock: Clock
    limiter: InFlightLimiter
    reservations: Reservations
    notices: RefusalNotices
    lockstep: Lockstep | None = None

    @staticmethod
    def of(
        policy: BudgetPolicy, ledger: Ledger, clock: Clock, lockstep: Lockstep | None = None
    ) -> Budget:
        return Budget(
            policy,
            ledger,
            clock,
            InFlightLimiter(policy.max_in_flight),
            Reservations(),
            RefusalNotices(),
            lockstep,
        )


class ModelGateway:
    def __init__(self, backend: ModelBackend, budget: Budget) -> None:
        self._backend = backend
        self._budget = budget

    async def complete(
        self,
        seat: EntityKey,
        request: CompletionRequest,
        *,
        timeout_s: float | None = None,
        world_at: int | None = None,
        world_instance: WorldInstanceId | None = None,
    ) -> GateOutcome:
        """One call. `timeout_s`, when given, is what is left of the caller's own bound (a consult's absolute
        deadline); the bound used is the smaller of it and `call_timeout_s`, and it covers the wait for the
        slot as well as the backend. A call cut in the backend is charged like a timeout (F-P6-1); a call cut
        before it reached the backend is `Failed` with reason `queue_timeout` and costs nothing.

        `world_at` and `world_instance` are the world instant the call is made for and its world, from the
        caller's Observation or fact: the world-day ceilings read them and nothing else (MA-3a).

        Under a `Lockstep` rule, the call is made by `_lockstep`: never `Failed`, never refused by a wall ceiling."""
        lockstep = self._budget.lockstep
        if lockstep is not None:
            return await self._lockstep(
                lockstep, seat, request, timeout_s, world_at, world_instance
            )
        return await self._once(seat, request, timeout_s, world_at, world_instance)

    async def _lockstep(
        self,
        lockstep: Lockstep,
        seat: EntityKey,
        request: CompletionRequest,
        timeout_s: float | None,
        world_at: int | None,
        world_instance: WorldInstanceId | None,
    ) -> GateOutcome:
        """The call asked again, identically, until it completes, is refused by a world-day ceiling, or has failed
        `attempts` times (§4.4 rules 2 and 3). Below the consult, so a consult never sees a `Failed` and its own
        re-ask path, whose request could differ, never runs; the cassette holds only the completion consumed."""
        failures = 0
        while True:
            outcome = await self._once(seat, request, timeout_s, world_at, world_instance)
            match outcome:
                case Refused(refusal) if refusal.limit in WALL_LIMITS:
                    await lockstep.sleep(lockstep.wall_wait_s)
                case Failed(failure):
                    failures += 1
                    if failures >= lockstep.attempts:
                        raise ModelUnavailable(seat, failures, failure.reason)
                    await lockstep.sleep(lockstep.backoff_s * failures)
                case _:
                    return outcome

    async def _once(
        self,
        seat: EntityKey,
        request: CompletionRequest,
        timeout_s: float | None,
        world_at: int | None,
        world_instance: WorldInstanceId | None,
    ) -> GateOutcome:
        canonical_json(request)
        budget = self._budget
        held = reservation(request)
        now = budget.clock.now()
        refusal = precheck(budget.policy, budget.ledger, budget.reservations, seat, now, held)
        if refusal is not None:
            if budget.notices.due(seat, refusal.limit, now):
                print(refusal_notice(seat, refusal), file=sys.stderr, flush=True)
            return Refused(refusal)
        day = WorldDay.of(world_instance, world_at)
        refusal = precheck_world_day(
            budget.policy, budget.ledger, budget.reservations, seat, day, held
        )
        if refusal is not None:
            if budget.notices.due_in(seat, refusal.limit, day):
                print(world_day_notice(seat, refusal, day), file=sys.stderr, flush=True)
            return Refused(refusal)
        limit = budget.policy.call_timeout_s
        if timeout_s is not None:
            limit = min(limit, timeout_s)
        budget.reservations.hold(seat, held, day)
        started: int | None = None
        before = requests_begun(self._backend)
        try:
            async with asyncio.timeout(limit) as bound:
                async with budget.limiter:
                    _still_open(bound)
                    started = budget.clock.now()
                    answer = await self._backend.complete(request)
        except TimeoutError:
            cut = _cut(self._backend, before)
            if cut == 0:
                started = None  # the bound ended before any request left: like a queue timeout, it costs nothing
            answer = BackendFailure(reason="timeout", requests=max(1, cut))
        except asyncio.CancelledError:
            cut = _cut(self._backend, before)
            if started is not None and cut > 0:
                budget.ledger.charge(seat, started, calls=cut, tokens=0, estimated=False, day=day)
            raise
        finally:
            budget.reservations.release(seat, held, day)
        if started is None:
            return Failed(BackendFailure(reason="queue_timeout"))
        if isinstance(answer, BackendFailure):
            budget.ledger.charge(
                seat, started, calls=answer.requests, tokens=0, estimated=False, day=day
            )
            return Failed(answer)
        usage = answer.usage
        budget.ledger.charge(
            seat,
            started,
            calls=answer.requests,
            tokens=usage.input_tokens + usage.output_tokens,
            estimated=usage.estimated,
            day=day,
        )
        return Completed(answer)

    def affords(
        self,
        seat: EntityKey,
        request: CompletionRequest,
        *,
        world_at: int | None = None,
        world_instance: WorldInstanceId | None = None,
    ) -> bool:
        """Whether `complete` would admit this request now: the same wall and world-day prechecks, made without a
        call, a charge, a reservation or a notice (`pr-dialogue-b2-fact-recalls.md` §4: asked before a re-ask)."""
        budget = self._budget
        held = reservation(request)
        refusal = precheck(
            budget.policy, budget.ledger, budget.reservations, seat, budget.clock.now(), held
        )
        if refusal is not None:
            return False
        day = WorldDay.of(world_instance, world_at)
        return (
            precheck_world_day(budget.policy, budget.ledger, budget.reservations, seat, day, held)
            is None
        )

    def sharing[G: ModelGateway](self, kind: type[G]) -> G:
        """A gateway of another kind over this one's backend and budget: one ledger, one recording, one
        in-flight limit. How a seat's assisted memory policy sees the router's `summarize` gateway through
        FG-c's `SummaryBoundaryGateway` (D-P6b-36). The router still owns, and closes, the backend."""
        return kind(self._backend, self._budget)

    async def aclose(self) -> None:
        await self._backend.aclose()

    def __repr__(self) -> str:
        return f"ModelGateway({self._backend!r})"


def requests_begun(backend: object) -> int | None:
    """A backend's running count of requests begun (`requests_sent`), when it keeps one: the HTTP adapter does, and
    the recording wrapper forwards it. `None` for a backend that sends one request per call."""
    sent = getattr(backend, "requests_sent", None)
    return sent if isinstance(sent, int) else None


def _cut(backend: object, before: int | None) -> int:
    """What a call cut by a timeout or a cancellation is charged: the requests the backend began to send during it,
    0 to 2 (red team 565-g6 §2b: a cut repeat without the schema is charged as two; §11.17: a call cut before its
    request left, e.g. a consult preempted while the backend was still preparing, is charged nothing). A backend
    that keeps no count is charged 1, as before. With two calls in flight on one backend the difference can include
    the other's request: an over-charge, never an under-charge."""
    after = requests_begun(backend)
    if before is None or after is None:
        return 1
    return min(2, max(0, after - before))


def _still_open(bound: asyncio.Timeout) -> None:
    """Raises `TimeoutError` when the bound has passed although the slot was granted: no backend call begins
    at or after it (the slot's waiter can be woken in the same loop turn the bound ends)."""
    when = bound.when()
    if when is not None and asyncio.get_running_loop().time() >= when:
        raise TimeoutError


class Router:
    """Tier → gateway, or None. Built from the operator's configuration (`config.build_router`)."""

    def __init__(self, gateways: Mapping[Tier, ModelGateway | None], budget: Budget) -> None:
        self._gateways = dict(gateways)
        self._budget = budget

    def for_tier(self, tier: Tier) -> ModelGateway | None:
        return self._gateways.get(tier)

    async def aclose(self) -> None:
        """Closes every gateway once (several tiers may share one), then the ledger."""
        closed: set[int] = set()
        for gateway in self._gateways.values():
            if gateway is not None and id(gateway) not in closed:
                closed.add(id(gateway))
                await gateway.aclose()
        self._budget.ledger.close()

    def __repr__(self) -> str:
        bound = {tier: gateway is not None for tier, gateway in self._gateways.items()}
        return f"Router({bound})"

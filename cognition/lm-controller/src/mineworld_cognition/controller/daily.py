"""An LM person's thinking rhythm: one uniform tick in world time, plus a walk I chose ending (`pr-lm-daily-life.md`
r4; operator rulings 2026-12-13; `audit-emergence.md` §7.1, Q-EM-1, Q-EM-2).

The operator ruled that no consult is a reminder: the behaviour and the thinking should emerge, not be patched in. So
nothing here knows about nights, meals or routines. A person is consulted:

```text
rhythm   every `think_every_minutes` of world time without a consult, while awake   "Time has passed; it is now HH:MM."
reached  a walk a `go` of mine started has ended                                     "I have arrived at <place>." /
                                                                                     "I stopped walking at <place>."
```

and, outside this module, on what they perceive: being spoken to, someone coming in, a word of how they feel changing
(`triggers.feeling_due`), waking. Whatever the person does with the hour, the meal or the bed is the model's own
thought, from the facts the prompt states (the clock, my home, my day, how I feel).

The period is the same for every Person, place and hour. Each seat's first tick has a phase in `[0, period)`, a seeded
hash of the seat (`phase_s`), so that seats do not all think at one instant; it carries no behaviour. A consult for
any reason restarts the tick. Neither kind is due while I am asleep: a sleeper perceives nothing (the world rule is
G-29's). A sleeper is still consulted when spoken to (talk wakes, by the world's rule) and on LE's `upcoming`, which
this module does not touch (Q-EM-3 removes `upcoming` in a separate PR).

Every function is pure in world time (I-LDL-4). `DailyState` is what a seat holds between observations; the lockstep
seat persists it (`SeatState.daily`), the hosted seat keeps it in process memory. `reached` is anchored on the
disclosed `walking` record, not on a runner's stride: armed by an accepted `go` (`armed`), it fires at the first
observation after that shows no walk of mine, the signal both runners already ingest (pr-research-parity §9).
"""

from __future__ import annotations

import hashlib

from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, EntityIdField, EntityKey, EventId
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.config import ControllerConfig
from mineworld_cognition.controller.prompt import DailyKind, Trigger
from mineworld_cognition.controller.situation import Situation, clock
from mineworld_cognition.controller.triggers import Pending

PRECEDENCE: tuple[DailyKind, ...] = ("reached", "rhythm")
WALK_TO = ActionTypeId("walk-to")


class DailyState(CognitionModel):
    """What a seat holds between observations for its rhythm. World seconds and ids only."""

    last_consult_at: int | None = None
    """When the seat was last consulted, on any trigger, or a rhythm trigger was offered; at the first observation,
    that instant less the seat's phase."""
    walk_to: EntityIdField | None = Field(default=None)
    """The destination of a walk an accepted `go` started, until it ends."""


def phase_s(seat: EntityKey, period_s: int) -> int:
    """The seat's phase in `[0, period_s)`: `sha256("rhythm:<seat>")`'s first eight bytes, modulo the period. Pure and
    seeded by the seat alone, so record and replay agree."""
    digest = hashlib.sha256(f"rhythm:{seat}".encode()).digest()
    return int.from_bytes(digest[:8], "big") % period_s


def rhythm_due(now: int, last_consult_at: int | None, period_s: int) -> bool:
    """`period_s` or more of world time since the last consult. Pure. Whether I am awake is the caller's."""
    return last_consult_at is not None and now - last_consult_at >= period_s


def reached_line(place: str, here: EntityId | None, walk_to: EntityId) -> str:
    """Where my walk ended, in my words: arrived at its destination, or stopped elsewhere. `place` is my place's
    label in the prompt."""
    if here == walk_to:
        return f"I have arrived at {place}."
    return f"I stopped walking at {place}."


def due(
    state: DailyState, situation: Situation, observation: Observation, config: ControllerConfig
) -> tuple[DailyState, dict[DailyKind, str]]:
    """Every rhythm trigger due at this observation, with its line, and the state with each marked. Pure."""
    now = situation.at
    awake = situation.asleep_since is None
    lines: dict[DailyKind, str] = {}
    marked = state
    if state.walk_to is not None and not situation.walking:
        marked = marked.model_copy(update={"walk_to": None})
        if awake:
            here = observation.self_location
            lines["reached"] = reached_line(
                situation.place, None if here is None else here.place.entity, state.walk_to
            )
    if awake and rhythm_due(now, state.last_consult_at, config.think_every_minutes * 60):
        lines["rhythm"] = f"Time has passed; it is now {clock(now)}."
    if lines:
        marked = marked.model_copy(update={"last_consult_at": now})
    return marked, lines


def offer(
    state: DailyState | None,
    situation: Situation,
    observation: Observation,
    config: ControllerConfig,
    pending: Pending,
    *,
    seat: EntityKey,
    event: EventId,
    received_at: float,
) -> DailyState:
    """At one observation: offers the first due rhythm trigger, by `PRECEDENCE`, to the pending slot, and returns the
    state with every due one marked. A seat's first observation (`state` `None`, as for a state file written before
    LDL) sets the baseline: the first tick falls `period - phase` after it. Off (`daily_life = false`), nothing is
    offered and the state is kept as it is."""
    period = config.think_every_minutes * 60
    current = (
        DailyState(last_consult_at=situation.at - phase_s(seat, period)) if state is None else state
    )
    if not config.daily_life:
        return current
    marked, lines = due(current, situation, observation, config)
    chosen: DailyKind | None = next((kind for kind in PRECEDENCE if kind in lines), None)
    if chosen is not None:
        pending.offer(
            Trigger(event=event, kind=chosen, speaker=None, words=lines[chosen]),
            situation.at,
            received_at,
        )
    return marked


def armed(state: DailyState | None, request: ActionRequest) -> DailyState:
    """After the world accepted `request`: a `walk-to` arms `reached` for its destination."""
    current = DailyState() if state is None else state
    destination = walk_destination(request)
    if request.action_type != WALK_TO or destination is None:
        return current
    return current.model_copy(update={"walk_to": destination})


def walk_destination(request: ActionRequest) -> EntityId | None:
    """The place of movement's `walk-to { to: { place: Location } }`, as `intent.py` builds it."""
    payload = request.payload.payload
    to = payload.get("to") if isinstance(payload, dict) else None
    location = to.get("place") if isinstance(to, dict) else None
    place = location.get("place") if isinstance(location, dict) else None
    entity = place.get("entity") if isinstance(place, dict) else None
    return EntityId(entity) if isinstance(entity, str) else None


def consulted(state: DailyState | None, at: int) -> DailyState:
    """After any consult, whatever its outcome: the tick restarts from `at`."""
    current = DailyState() if state is None else state
    return current.model_copy(update={"last_consult_at": at})

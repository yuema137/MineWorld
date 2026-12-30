"""When an LM person thinks, beyond what they perceive others do (`pr-lm-daily-life.md` r5; operator rulings 2026-12-13;
`audit-emergence.md` §7.1, Q-EM-1, Q-EM-2).

The operator ruled that no consult is a reminder, and then that a fixed rhythm is too rigid: people think when (1) they
perceive a change (spoken to, someone coming in, arriving), (2) a state they feel crosses a band (hunger, sleepiness),
or (3) their own activity ends or their own commitment's time comes. (1) and (2) are `triggers.detect`, `Greetings`
and `triggers.feeling_due` (which also tells waking, so a `sleep-until` or a sleep ending is a consult). This module adds
the rest of (3), and an interim rhythm:

```text
reached  a walk a `go` of mine started has ended (3)                "I have arrived at <place>." / "I stopped walking at <place>."
                                                                    or, told by the fact, "I got stuck on a walk. I am at <place>."
agenda   a part of my own agenda has begun (3)                      "My day moves on: <label> at <place> until HH:MM."
rhythm   INTERIM: every `think_every_minutes` without a consult     "Time has passed; it is now HH:MM."
```

`agenda` is my own commitment's time coming, as schedule discloses my agenda to me alone; whether I keep it is mine to
decide. It is due at the first observation of a new part while I am awake; a part that begins while I sleep is marked
seen (waking is a `feeling` consult with the part in view). A seat's first observation only sets the baseline: the part
in force did not begin then. A job's shift is a part of the agenda in every shipped world (its routine names it), so it
needs no trigger of its own.

`rhythm` is a declared interim parameter, "interim until the motivation pack, then off by default" (operator,
2026-12-13): `think_every_minutes = 0` turns it off; any consult restarts it; each seat's first tick has a seeded phase.
No kind here is due while I am asleep: a sleeper learns nothing around them (the world rule is `ARC-408`).

Every function is pure in world time (I-LDL-4). `DailyState` is what a seat holds between observations; the lockstep
seat persists it (`SeatState.daily`), the hosted seat keeps it in process memory. `reached` is anchored on the
disclosed `walking` record, not on a runner's stride: armed by an accepted `go` (`armed`), it fires at the first
observation after that shows no walk of mine (pr-research-parity §9).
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
from mineworld_cognition.controller.walk_end import WalkEnd

PRECEDENCE: tuple[DailyKind, ...] = ("reached", "agenda", "rhythm")
WALK_TO = ActionTypeId("walk-to")


class DailyState(CognitionModel):
    """What a seat holds between observations for these consults. World seconds and ids only."""

    last_consult_at: int | None = None
    """When the seat was last consulted, on any trigger, or one of these was offered; at the first observation, that
    instant less the seat's phase."""
    walk_to: EntityIdField | None = Field(default=None)
    """The destination of a walk an accepted `go` started, until it ends."""
    part_since: int | None = None
    """The `since` of the last part of my agenda seen."""


def phase_s(seat: EntityKey, period_s: int) -> int:
    """The seat's phase in `[0, period_s)`: `sha256("rhythm:<seat>")`'s first eight bytes, modulo the period. Pure and
    seeded by the seat alone, so record and replay agree. 0 for a rhythm that is off."""
    if period_s <= 0:
        return 0
    digest = hashlib.sha256(f"rhythm:{seat}".encode()).digest()
    return int.from_bytes(digest[:8], "big") % period_s


def rhythm_due(now: int, last_consult_at: int | None, period_s: int) -> bool:
    """`period_s` or more of world time since the last consult; never for a period of 0 (off). Pure. Whether I am
    awake is the caller's."""
    return period_s > 0 and last_consult_at is not None and now - last_consult_at >= period_s


def reached_line(
    place: str, here: EntityId | None, walk_to: EntityId, end: WalkEnd | None = None
) -> str:
    """Where my walk ended, in my words: as the world told me (`end`), else arrived at its destination, or stopped
    elsewhere. `place` is my place's label in the prompt."""
    told = WalkEnd.of(end, walk_to)
    if told is not None:
        return f"{told}. I am at {place}."
    if here == walk_to:
        return f"I have arrived at {place}."
    return f"I stopped walking at {place}."


def due(
    state: DailyState,
    situation: Situation,
    observation: Observation,
    config: ControllerConfig,
    end: WalkEnd | None = None,
) -> tuple[DailyState, dict[DailyKind, str]]:
    """Every kind due at this observation, with its line, and the state with each marked. Pure."""
    now = situation.at
    awake = situation.asleep_since is None
    lines: dict[DailyKind, str] = {}
    marked = state
    if state.walk_to is not None and not situation.walking:
        marked = marked.model_copy(update={"walk_to": None})
        if awake:
            here = observation.self_location
            lines["reached"] = reached_line(
                situation.place, None if here is None else here.place.entity, state.walk_to, end
            )
    part = situation.now_part
    if part is not None and part.since != state.part_since:
        marked = marked.model_copy(update={"part_since": part.since})
        if awake:
            where = next(
                (p.label for p in situation.places if p.entity == part.place), situation.place
            )
            lines["agenda"] = f"My day moves on: {part.label} at {where} until {clock(part.until)}."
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
    end: WalkEnd | None = None,
) -> DailyState:
    """At one observation: offers the first due kind, by `PRECEDENCE`, to the pending slot, and returns the state with
    every due one marked. A seat's first observation (`state` `None`, as for a state file written before LDL) sets the
    baseline: the part in force is seen, and the first tick falls `period - phase` after it. Off (`daily_life =
    false`), nothing is offered and the state is kept as it is."""
    period = config.think_every_minutes * 60
    if state is None:
        part = situation.now_part
        return DailyState(
            last_consult_at=situation.at - phase_s(seat, period),
            part_since=None if part is None else part.since,
        )
    if not config.daily_life:
        return state
    marked, lines = due(state, situation, observation, config, end)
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
    """After any consult, whatever its outcome: the rhythm restarts from `at`."""
    current = DailyState() if state is None else state
    return current.model_copy(update={"last_consult_at": at})

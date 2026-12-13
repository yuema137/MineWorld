"""The daily-life triggers: an LM seat is asked to think at the turns of its day (`pr-lm-daily-life.md` D-LDL-4 to
D-LDL-7, G-25).

`rule` and `motivated` are consulted every stride; an LM seat only on triggers. These five give it a moment to
decide where a day turns, each a fact the person perceives, never advice (I-LDL-2):

```text
part     a part of my routine has begun and I am not at its place   "My day moves on: <label> at <place> until HH:MM."
night    the night window, then every `reconsider_minutes` awake     "I notice the time: HH:MM."
meal     once per meal time, inside its window                       "I notice the time: HH:MM."
idle     away from my routine's place, no consult for a while        "I notice the time: HH:MM."
reached  a walk a `go` of mine started has ended                     "I have arrived at <place>." / "I stopped walking at <place>."
```

None is due while I am asleep or walking. Each is inert without the pack it reads: `part` and `idle` need my agenda,
`night` a `sleep` or `sleep-until` affordance (the world has the sleep pack), `meal` a hunger word or my food-energy
reserve. When several are due at one observation one trigger is offered, in the order `reached > part > night > meal >
idle`, and every due one is marked asked: the consult shows the whole situation.

Every function here is pure in world time (I-LDL-4): no clock, no randomness, no I/O. `DailyState` is what a seat
holds between observations; the lockstep seat persists it (`SeatState.daily`), the hosted seat keeps it in process
memory. `reached` is anchored on the disclosed `walking` record, not on a runner's stride: armed by an accepted `go`
(`armed`), it fires at the first observation after that shows no walk of mine. That is the signal both runners
already ingest, so it holds when the walk is no longer paced by the host (pr-research-parity §9).
"""

from __future__ import annotations

from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, EntityIdField, EventId
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.config import ControllerConfig
from mineworld_cognition.controller.prompt import DailyKind, Trigger
from mineworld_cognition.controller.situation import CurrentPart, Situation, clock
from mineworld_cognition.controller.triggers import Pending

DAY_S = 86_400
PRECEDENCE: tuple[DailyKind, ...] = ("reached", "part", "night", "meal", "idle")
SLEEP_ACTIONS = frozenset({ActionTypeId("sleep"), ActionTypeId("sleep-until")})
HUNGER = "hunger"
"""The need whose word shows that the world has hunger (the needs pack's name for it)."""


class DailyState(CognitionModel):
    """What a seat holds between observations for its daily-life triggers. World seconds and ids only."""

    part_since: int | None = None
    """The `since` of the last routine part seen."""
    night_asked_at: int | None = None
    """When `night` was last asked."""
    meals_asked: tuple[int, ...] = ()
    """The meal-time instants (a day's start plus the time) asked, of the last day."""
    last_consult_at: int | None = None
    """When the seat was last consulted, on any trigger, or a daily trigger was offered."""
    walk_to: EntityIdField | None = Field(default=None)
    """The destination of a walk an accepted `go` started, until it ends."""


def minute_of(text: str) -> int:
    """`HH:MM` (validated by the configuration's pattern) as minutes after midnight."""
    hours, minutes = text.split(":")
    return int(hours) * 60 + int(minutes)


def part_due(part: CurrentPart | None, seen_since: int | None) -> bool:
    """A routine part I have not seen begin, whose place I am not at. Pure. Whether I am awake and still is the
    caller's: a part seen while asleep or walking is marked seen all the same."""
    return part is not None and part.since != seen_since and not part.here


def night_start(now: int, night_from: int, night_until: int) -> int | None:
    """The instant the night `now` is in began, or `None` outside the night. Minutes of the day; it may wrap
    midnight."""
    day = now - now % DAY_S
    minute = now % DAY_S // 60
    if night_from < night_until:
        return day + night_from * 60 if night_from <= minute < night_until else None
    if minute >= night_from:
        return day + night_from * 60
    return day - DAY_S + night_from * 60 if minute < night_until else None


def night_due(
    now: int, asked_at: int | None, night_from: int, night_until: int, every_s: int
) -> bool:
    """Inside the night: not asked yet this night, or asked `every_s` or more ago. Pure."""
    start = night_start(now, night_from, night_until)
    if start is None:
        return False
    return asked_at is None or asked_at < start or now - asked_at >= every_s


def meal_due(
    now: int, asked: tuple[int, ...], meal_minutes: tuple[int, ...], window_s: int
) -> int | None:
    """The meal time whose window `[time, time + window_s)` holds `now` and that is not asked yet, as its instant;
    `None` when there is none. A window that a resume jumped over is never asked late. Pure."""
    day = now - now % DAY_S
    for minute in meal_minutes:
        for start in (day + minute * 60, day - DAY_S + minute * 60):
            if start <= now < start + window_s and start not in asked:
                return start
    return None


def idle_due(now: int, part: CurrentPart | None, last_consult_at: int | None, every_s: int) -> bool:
    """Away from the place of the part in force, with no consult for `every_s` or more. Pure."""
    if part is None or part.here or last_consult_at is None:
        return False
    return now - last_consult_at >= every_s


def reached_line(place: str, here: EntityId | None, walk_to: EntityId) -> str:
    """Where my walk ended, in my words: arrived at its destination, or stopped elsewhere. `place` is my place's
    label in the prompt."""
    if here == walk_to:
        return f"I have arrived at {place}."
    return f"I stopped walking at {place}."


def due(
    state: DailyState, situation: Situation, observation: Observation, config: ControllerConfig
) -> tuple[DailyState, dict[DailyKind, str]]:
    """Every daily trigger due at this observation, with its line, and the state with each marked asked. Pure."""
    now = situation.at
    awake = situation.asleep_since is None
    still = awake and not situation.walking
    part = situation.now_part
    lines: dict[DailyKind, str] = {}
    marked = state
    if part is not None and part.since != state.part_since:
        marked = marked.model_copy(update={"part_since": part.since})
        if still and part_due(part, state.part_since):
            where = next((p.label for p in situation.places if p.entity == part.place), "somewhere")
            lines["part"] = f"My day moves on: {part.label} at {where} until {clock(part.until)}."
    if state.walk_to is not None and not situation.walking:
        marked = marked.model_copy(update={"walk_to": None})
        if awake:
            here = observation.self_location
            lines["reached"] = reached_line(
                situation.place, None if here is None else here.place.entity, state.walk_to
            )
    if not still:
        return marked, lines
    every_s = config.reconsider_minutes * 60
    time_line = f"I notice the time: {clock(now)}."
    sleeps = any(a.action_type in SLEEP_ACTIONS for a in observation.affordances)
    night = night_due(
        now,
        state.night_asked_at,
        minute_of(config.night_from),
        minute_of(config.night_until),
        every_s,
    )
    if sleeps and night:
        lines["night"] = time_line
        marked = marked.model_copy(update={"night_asked_at": now})
    hungry = situation.food_energy is not None or any(f.need == HUNGER for f in situation.feelings)
    meal = meal_due(now, state.meals_asked, tuple(minute_of(m) for m in config.meal_times), every_s)
    if hungry and meal is not None:
        lines["meal"] = time_line
        kept = tuple(at for at in state.meals_asked if at > now - DAY_S - every_s)
        marked = marked.model_copy(update={"meals_asked": (*kept, meal)})
    if idle_due(now, part, state.last_consult_at, every_s):
        lines["idle"] = time_line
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
    event: EventId,
    received_at: float,
) -> DailyState:
    """At one observation: offers the first due daily trigger, by `PRECEDENCE`, to the pending slot, and returns the
    state with every due one marked. A seat's first observation (`state` `None`, as for a state file written before
    LDL) sets the baseline: no consult has been seen, so `idle` counts from now. Off (`daily_life = false`), nothing
    is offered and the state is kept as it is."""
    current = DailyState(last_consult_at=situation.at) if state is None else state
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


WALK_TO = ActionTypeId("walk-to")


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
    """After any consult, whatever its outcome: `idle` counts from `at`."""
    current = DailyState() if state is None else state
    return current.model_copy(update={"last_consult_at": at})

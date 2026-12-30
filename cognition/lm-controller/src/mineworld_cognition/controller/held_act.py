"""An act that waits for the end of my own line (`pr-what-i-have-and-who-sleeps.md` D, `ARC-420`).

A decision may hold words and an act (`parts`). When the world takes the words and then answers the act with `busy`, and
my line has not ended yet, the act is held: it is sent once more when the line is over, and no model is asked. The hold
names no act. That one cannot be done while speaking is what the world says of it, act by act.

```text
wait      the line goes on
send      the first observation at or after its end, where I decided, with the act open again
lapse     I did something else, am elsewhere, it is not open or was refused, or it is `held_act_minutes` too late.
          The next prompt says so once, with the time of the decision
```

`due` is a pure function of the held act and one observation. `HeldActs` is what a seat keeps: the act, and what lapsed
and has not been told. A hosted seat has the act in its memory home, a lockstep seat in its state file.
"""

from __future__ import annotations

from collections.abc import Callable
from dataclasses import dataclass
from typing import Literal

from mineworld_sdk import offers
from mineworld_sdk.offers import NotOffered
from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import (
    ActionTypeIdField,
    EntityIdField,
    JsonValue,
    WorldInstanceIdField,
)

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.memory.home import SeatView

HELD_META = "held_act"
"""The row of a hosted seat's memory that holds its held act; empty when there is none."""

TOO_LATE = "the moment had passed"
SOMETHING_ELSE = "I did something else first"
ELSEWHERE = "I was somewhere else by then"
NOT_OPEN = "it was no longer possible"


class HeldAct(CognitionModel):
    """What I decided to do beside words, until my line is over."""

    request: ActionRequest
    as_offered: bool
    """The world made the payload, not the person: a newer offer of the same kind may say it differently."""
    until: int
    """The world second my line ends."""
    place: EntityIdField | None
    """Where I was when I decided."""
    decided_at: int
    wanted: str
    """That it did not come about, as the next prompt says it should it lapse."""
    consult: int | None = None
    """The decision it is from. The host sets it."""
    why: str | None = None
    invented: bool = False
    recalls: tuple[str, ...] = ()
    """What `reasons.Sending` says of it, with `[controller] keep_reasons`."""


@dataclass(frozen=True)
class Lapsed:
    reason: str


def not_done(decided_at: int, wanted: str, reason: str) -> str:
    """What the next prompt says of something decided that did not come about: a past fact, no advice. It carries its
    time, as a remembered line does, since the next prompt may be a night later."""
    return f"Day {day_number(decided_at)} {clock(decided_at)}: {wanted}: {reason}."


def whereabouts(observation: Observation) -> EntityIdField | None:
    location = observation.self_location
    return None if location is None else location.place.entity


def due(
    held: HeldAct, observation: Observation, most_s: int | None
) -> ActionRequest | Lapsed | None:
    """What becomes of `held` at `observation`: its request now, its lapse, or `None` while it waits. `most_s`: how long
    after the line's end it may still be done; `None` where every step may be long (a lockstep run)."""
    if whereabouts(observation) != held.place:
        return Lapsed(ELSEWHERE)
    if observation.at < held.until:
        return None
    if most_s is not None and observation.at - held.until > most_s:
        return Lapsed(TOO_LATE)
    request = held.request
    try:
        payload = _offered_now(held, observation) if held.as_offered else request.payload.payload
        return offers.request(
            observation, request.action_type, target=request.target, payload=payload
        )
    except NotOffered:
        return Lapsed(NOT_OPEN)


def _offered_now(held: HeldAct, observation: Observation) -> JsonValue:
    """The payload to send for an act that was offered complete: the same one while it is offered, else the only other
    one of its kind and target."""
    request = held.request
    open_now = [
        offer.payload
        for offer in observation.affordances
        if (offer.action_type, offer.target) == (request.action_type, request.target)
        and offer.available
        and offer.payload is not None
    ]
    if request.payload.payload in open_now:
        return request.payload.payload
    if len(open_now) != 1:
        raise NotOffered(f"{request.action_type!r} is not offered as it was decided")
    return open_now[0]


class HeldActRecord(CognitionModel):
    """What became of an act that a decision's row calls `held`. Not a consult: no model was called."""

    kind: Literal["held-act"] = "held-act"
    seat: str
    world_instance: WorldInstanceIdField
    consult: int | None
    """The decision it is from (`DecisionRecord.consult`)."""
    action_type: ActionTypeIdField
    at: int
    """The world second of the observation it was sent or given up on."""
    became: str
    """The world's answer as `scheduled.logged_answer` writes it, or `lost`; `replaced` when I did the like myself before; `lapsed` when it was given up."""
    reason: str | None = None
    """Why it did not happen, as the person is told."""


class HeldActs:
    """The act a seat holds, and what lapsed and no prompt has said yet. `ended` is told of each act once it is over."""

    def __init__(self, ended: Callable[[HeldAct, int, str, str | None], None]) -> None:
        self.held: HeldAct | None = None
        self._ended = ended
        self._lapsed: tuple[str, ...] = ()

    def hold(self, act: HeldAct, at: int) -> None:
        self.lapse(SOMETHING_ELSE, at)
        self.held = act

    def take(self) -> HeldAct | None:
        """The held act, held no longer: it is about to be sent, and is never sent twice."""
        act, self.held = self.held, None
        return act

    def acted(self, request: ActionRequest, at: int) -> None:
        """The world accepted `request` of mine. When it is of the held act's kind, it takes its place, and there is
        nothing to tell."""
        held = self.held
        if held is None:
            return
        same = (held.request.action_type, held.request.target)
        if (request.action_type, request.target) == same:
            self.held = None
            self._ended(held, at, "replaced", None)
        else:
            self.lapse(SOMETHING_ELSE, at)

    def lapse(self, reason: str, at: int) -> None:
        act = self.take()
        if act is not None:
            self.gave_up(act, reason, at)

    def gave_up(self, act: HeldAct, reason: str, at: int, became: str = "lapsed") -> None:
        """`act` is over and did not happen."""
        self._lapsed = (*self._lapsed, not_done(act.decided_at, act.wanted, reason))
        self._ended(act, at, became, reason)

    def sent(self, act: HeldAct, answer: str, at: int) -> None:
        self._ended(act, at, answer, None)

    @property
    def lapsed(self) -> tuple[str, ...]:
        return self._lapsed

    def told(self) -> tuple[str, ...]:
        """What the prompt that is made now says of what lapsed."""
        lapsed, self._lapsed = self._lapsed, ()
        return lapsed

    def load(self, store: SeatView) -> None:
        """What a hosted seat last kept; nothing for a home written before."""
        try:
            kept = store.meta(HELD_META)
        except KeyError:
            return
        self.held = HeldAct.model_validate_json(kept) if kept else None

    def write(self, store: SeatView) -> None:
        """Keeps the held act in a hosted seat's memory, or that there is none. Under the home's lock."""
        kept = "" if self.held is None else self.held.model_dump_json()
        try:
            unchanged = store.meta(HELD_META) == kept
        except KeyError:
            unchanged = not kept
        if not unchanged:
            store.set_meta(HELD_META, kept)

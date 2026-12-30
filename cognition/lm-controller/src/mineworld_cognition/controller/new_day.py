"""A day I have not seen before (G-29 D8): the occasion of a filler whose work is daily.

A person learns that it is a new day by being awake in it. So this is read from what I see, never from the world's fact
at midnight, which somebody asleep does not learn:

    due at the first Observation in which I am awake and whose day differs from the last day handled

Awake at midnight, that is the first Observation after it. Asleep then, it is the first one after waking, and several
days slept through give one occasion. A seat's first Observation, asleep or awake, sets the day and is no occasion:
that day did not begin then. A day counts as handled when it is seen, whether or not a filler had anything to say of it.
Where the world discloses no day there is none.

The occasion then waits for a thought of mine (`Pending.add`): it joins what I notice in the same moment, as that I am
awake again, and comes after what somebody says to me. It is over when a consult that tells it begins. Both parts are kept
with the seat, so that a restart neither loses the occasion nor repeats it."""

from __future__ import annotations

from collections.abc import Callable
from typing import Final

from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EventId

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.prompt import WORDED_KINDS, Trigger
from mineworld_cognition.controller.situation import observer_asleep, whole
from mineworld_cognition.controller.triggers import Pending
from mineworld_cognition.memory.home import SeatView

CALENDAR_DAY: Final = "calendar-day"
"""calendar's record of the day, disclosed about the place I am in."""
DAY_META: Final = "new-day"


class DayState(CognitionModel):
    handled: int | None = None
    """When the last day handled began, in world seconds."""
    waits: str | None = None
    """What the last day said to the fillers, while no consult has told it."""


class NewDay:
    def __init__(self, state: DayState | None = None) -> None:
        self.state = self._kept = DayState() if state is None else state

    def offer(
        self,
        observation: Observation,
        line: Callable[[], str | None],
        store: SeatView,
        pending: Pending,
        received_at: float,
    ) -> None:
        """Takes in what I see. `line` is what a new day says to the fillers listed now, asked only on a new day."""
        if self._begins(observation):
            self._now(waits=line())
        words = self.state.waits
        if words is not None and not observer_asleep(observation):
            event = store.cursor() or EventId("0")
            trigger = Trigger(event=event, kind="due", speaker=None, words=words)
            pending.add(trigger, observation.at, received_at, words)

    def _begins(self, observation: Observation) -> bool:
        """Whether `observation` shows me, awake, a day I had not seen."""
        day, handled = day_of(observation), self.state.handled
        if day is None or day == handled:
            return False
        if handled is not None and observer_asleep(observation):
            return False
        self._now(handled=day)
        return handled is not None

    def consulted(self, trigger: Trigger) -> None:
        """A consult begins on `trigger`."""
        waits = self.state.waits
        if (
            waits is not None
            and trigger.kind in WORDED_KINDS
            and set(waits.split("\n")) <= set(trigger.words.split("\n"))
        ):
            self._now(waits=None)

    def _now(self, **changed: object) -> None:
        self.state = self.state.model_copy(update=changed)

    @classmethod
    def load(cls, store: SeatView) -> NewDay:
        """What a hosted seat last kept."""
        try:
            return cls(DayState.model_validate_json(store.meta(DAY_META)))
        except KeyError:
            return cls()

    def keep(self, store: SeatView) -> None:
        """Writes the state to a hosted seat's memory, when it is not what was last written there."""
        if self.state != self._kept:
            store.set_meta(DAY_META, self.state.model_dump_json(exclude_defaults=True))
            self._kept = self.state


def day_of(observation: Observation) -> int | None:
    """When the day that the world shows me began."""
    for entity in observation.entities:
        for record in entity.components:
            if record.component_type == CALENDAR_DAY and isinstance(record.payload, dict):
                return whole(record.payload.get("day_start"))
    return None

"""Getting an item is a change I notice (`received`, `pr-da-words-and-act.md` D-DA-3; `[controller] notice_received`).

What I hold is compared between two observations made awake, kind by kind, so every way of getting an item counts:
bought, given, picked up. No food, shop or act is named here. Who gave it is said only when a fact I perceived names them.

A gain is told once. Until a consult has told it, it waits here, so it is never lost behind a person's words, and what I
no longer hold by then is not told. Asleep I notice nothing: the comparison stays with what I last saw awake.
"""

from __future__ import annotations

from collections.abc import Sequence

from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityIdField
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.situation import component, item_names, observer_asleep, whole
from mineworld_cognition.controller.triggers import body_of, person_of
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import NameBook

HOLDINGS = "holdings"
ITEMS_TRANSFERRED = "items-transferred"
RECEIVED_META = "received"
"""The row of a hosted seat's memory that holds its `ReceivedState`; a lockstep seat has it in its state file."""


class Giver(CognitionModel):
    item: EntityIdField
    giver: EntityIdField
    at: int


class ReceivedState(CognitionModel):
    """What a seat holds between observations for this. Ids, names and counts only."""

    held: dict[EntityIdField, int] | None = None
    """What I held at my last observation awake; `None` before the first, which only sets it."""
    gained: dict[EntityIdField, int] = Field(default_factory=dict[EntityIdField, int])
    """What I have got since and not been told."""
    names: dict[EntityIdField, str] = Field(default_factory=dict[EntityIdField, str])
    """The names of the gained kinds, as the place where I got them gave them."""
    givers: tuple[Giver, ...] = ()
    """Who handed me what, from the facts I perceived."""
    told: str = ""
    """The line that waits for a consult; empty when none does."""


class Received:
    def __init__(self, state: ReceivedState | None = None) -> None:
        self.state = ReceivedState() if state is None else state
        self._kept = self.state

    def heard(self, facts: Sequence[PerceivedEvent], me: EntityId) -> None:
        """Remembers who handed me an item. The holdings, not these facts, say that I have it."""
        handed: list[Giver] = []
        for fact in facts:
            body = body_of(fact)
            if fact.event_type != ITEMS_TRANSFERRED or person_of(body, "to") != me:
                continue
            item, giver = person_of(body, "item"), person_of(body, "from")
            if item is not None and giver is not None:
                handed.append(Giver(item=item, giver=giver, at=fact.at))
        if handed:
            self._now(givers=(*self.state.givers, *handed))

    def observed(self, observation: Observation, names: NameBook) -> tuple[str, str] | None:
        """The line to tell now, and the one it replaces, if that still waits; `None` when there is neither. The new line
        is empty when what waited to be told is gone again."""
        if observer_asleep(observation):
            return None
        state, held = self.state, holdings(observation)
        before = held if state.held is None else state.held
        gained = {
            item: min(state.gained.get(item, 0) + max(count - before.get(item, 0), 0), count)
            for item, count in held.items()
        }
        gained = {item: count for item, count in gained.items() if count > 0}
        catalogue = item_names(observation)
        labels = {
            item: catalogue.get(item) or state.names.get(item) or names.name(item) or "an item"
            for item in gained
        }
        # A fact can run ahead of the observation that shows its item, never behind a later one.
        givers = tuple(
            each for each in state.givers if each.item in gained or each.at >= observation.at
        )
        earlier = state.told
        line = _line(gained, held, labels, givers, names)
        self._now(held=held, gained=gained, names=labels, givers=givers, told=line)
        return (line, earlier) if line or earlier else None

    def consulted(self, trigger: Trigger) -> None:
        """A consult begins on `trigger`: what it tells is told."""
        if self.state.told and self.state.told in trigger.words.split("\n"):
            self._now(gained={}, names={}, givers=(), told="")

    @staticmethod
    def load(store: SeatView) -> Received:
        """What a hosted seat last kept; the start for a home written before, or with the switch off."""
        try:
            return Received(ReceivedState.model_validate_json(store.meta(RECEIVED_META)))
        except KeyError:
            return Received()

    def keep(self, store: SeatView) -> None:
        """Writes the state to the seat's memory, when it is not what was last written there."""
        if self.state != self._kept:
            store.set_meta(RECEIVED_META, self.state.model_dump_json())
            self._kept = self.state

    def _now(self, **changed: object) -> None:
        self.state = self.state.model_copy(update=changed)


def holdings(observation: Observation) -> dict[EntityId, int]:
    """What I hold, by kind, as inventory discloses it to me."""
    record = component(observation, HOLDINGS)
    entries = record.get("held") if isinstance(record, dict) else None
    held: dict[EntityId, int] = {}
    for entry in entries if isinstance(entries, list) else []:
        if not isinstance(entry, dict):
            continue
        item, count = person_of(entry, "item"), whole(entry.get("count"))
        if item is not None and count is not None and count > 0:
            held[item] = count
    return held


def _line(
    gained: dict[EntityId, int],
    held: dict[EntityId, int],
    labels: dict[EntityId, str],
    givers: Sequence[Giver],
    names: NameBook,
) -> str:
    """ "I now have: Bread from Everyday Mart; Soup (2 more, 3 in all)."; empty when nothing was gained."""
    parts: list[str] = []
    for item, count in gained.items():
        said = labels[item]
        if held[item] > count:
            said += f" ({count} more, {held[item]} in all)"
        elif count > 1:
            said += f" ({count})"
        known = dict.fromkeys(names.name(each.giver) for each in givers if each.item == item)
        # One unnamed giver leaves the source open: naming the others would claim all of it for them.
        if known and None not in known:
            said += " from " + " and ".join(name for name in known if name is not None)
        parts.append(said)
    return "" if not parts else f"I now have: {'; '.join(parts)}."

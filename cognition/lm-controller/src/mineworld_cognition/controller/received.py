"""Getting an item is a change I notice (`received`, `pr-da-words-and-act.md` D-DA-3; `[controller] notice_received`).

What I hold is compared between two observations made awake, kind by kind, so every way of getting an item counts:
bought, given, picked up. No food, shop or act is named here. Who gave it is said only when a fact I perceived names them.

A gain is told once. Until a model has answered the consult that told it, it is kept here, so it is not lost behind a
person's words, with an abandoned consult or with the process; what I no longer hold by then is not told. Asleep I notice
nothing: the comparison stays with what I last saw awake.

```text
gained     observed        waits to be told
           consulted       is being told (`telling`), and what I get meanwhile is told apart
           answered        told
           given back      the consult was abandoned: waits again
           unanswered      the consult ended without a model's answer: waits, but only joins the next thought I have, so a
                           model that does not answer is not asked again at every observation
```
"""

from __future__ import annotations

from collections.abc import Sequence
from typing import NamedTuple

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
    count: int
    at: int


class Gain(CognitionModel):
    """What I have got. Ids, names and counts only."""

    gained: dict[EntityIdField, int] = Field(default_factory=dict[EntityIdField, int])
    names: dict[EntityIdField, str] = Field(default_factory=dict[EntityIdField, str])
    """The names of the gained kinds, as the place where I got them gave them."""
    givers: tuple[Giver, ...] = ()
    """Who handed me what, from the facts I perceived."""


class ReceivedState(Gain):
    """What a seat holds between observations for this: what I have got and not been told, and the rest."""

    held: dict[EntityIdField, int] | None = None
    """What I held at my last observation awake; `None` before the first, which only sets it."""
    since: int | None = None
    """When that first observation was. What was handed to me before it explains no gain."""
    told: str = ""
    """The line that waits for a consult; empty when none does."""
    telling: Gain | None = None
    """What the running consult tells."""
    joins: bool = False
    """What waits was in a consult no model answered: it raises no thought of its own."""


class Notice(NamedTuple):
    words: str
    """The line to tell now; empty when what waited to be told is gone again."""
    instead_of: str
    """The line it replaces, if that still waits."""
    joins: bool
    """Whether it only joins a thought that waits already."""


class Received:
    def __init__(self, state: ReceivedState | None = None) -> None:
        self.state = ReceivedState() if state is None else state
        self._kept = self.state

    def heard(self, facts: Sequence[PerceivedEvent], me: EntityId) -> None:
        """Remembers who handed me an item, and how many. The holdings, not these facts, say that I have it. `facts` are
        new to me: a history sent again would name people for items they never gave me now."""
        handed: list[Giver] = []
        for fact in facts:
            body = body_of(fact)
            if fact.event_type != ITEMS_TRANSFERRED or person_of(body, "to") != me:
                continue
            item, giver = person_of(body, "item"), person_of(body, "from")
            count, since = whole(body.get("count")), self.state.since
            if item is None or giver is None or count is None:
                continue
            if since is None or fact.at >= since:
                handed.append(Giver(item=item, giver=giver, count=count, at=fact.at))
        if handed:
            self._now(givers=(*self.state.givers, *handed))

    def observed(self, observation: Observation, names: NameBook) -> Notice | None:
        """What there is to tell now; `None` when nothing waits or did."""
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
        # A fact usually runs ahead of the observation that shows its item: until then it names nobody. A hosted seat may
        # also take it in after that observation, and then it still names the giver of what waits.
        shown = tuple(each for each in state.givers if each.at <= observation.at)
        ahead = tuple(each for each in state.givers if each.at > observation.at)
        shown = _still_mine(shown, gained)
        line = _line(gained, held, labels, shown, names)
        joins = state.joins and all(
            count <= state.gained.get(item, 0) for item, count in gained.items()
        )
        self._now(
            held=held,
            since=observation.at if state.since is None else state.since,
            gained=gained,
            names=labels,
            givers=(*shown, *ahead),
            told=line,
            joins=joins,
        )
        return Notice(line, state.told, joins) if line or state.told else None

    def consulted(self, trigger: Trigger) -> None:
        """A consult begins on `trigger`: what its words hold is being told, until it is known what became of it."""
        state = self.state
        if state.told and state.told in trigger.words.split("\n"):
            telling = Gain(gained=state.gained, names=state.names, givers=state.givers)
            self._now(telling=telling, gained={}, names={}, givers=(), told="", joins=False)

    def ended(self, answered: bool) -> None:
        """The consult has ended. With no model's answer, what it was to tell waits for my next thought."""
        if self.state.telling is None:
            return
        if answered:
            self._now(telling=None)
        else:
            self.give_back()
            self._now(joins=True)

    def give_back(self) -> None:
        """What a consult that never ended was to tell waits again; nothing when none was. The next observation makes the
        line, and leaves out what I no longer hold."""
        state = self.state
        if state.telling is None:
            return
        back = state.telling
        gained = {
            item: back.gained.get(item, 0) + state.gained.get(item, 0)
            for item in (*back.gained, *(each for each in state.gained if each not in back.gained))
        }
        self._now(
            telling=None,
            gained=gained,
            names=back.names | state.names,
            givers=(*back.givers, *state.givers),
        )

    @staticmethod
    def load(store: SeatView) -> Received:
        """What a hosted seat last kept; the start for a home written before, or with the switch off. What a consult was
        telling when the process ended is in it, and the seat gives it back before its first turn."""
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


def _still_mine(givers: Sequence[Giver], gained: dict[EntityId, int]) -> tuple[Giver, ...]:
    """The givers of what I have got and still hold. When I hold fewer than one giver handed me, that many are theirs; when
    several did, nobody can tell whose are left, so none is named. Else what I pick up later would be put down to them."""
    left: list[Giver] = []
    for item, count in gained.items():
        ours = [each for each in givers if each.item == item]
        if sum(each.count for each in ours) <= count:
            left.extend(ours)
        elif len({each.giver for each in ours}) == 1:
            left.append(ours[-1].model_copy(update={"count": count}))
    return tuple(left)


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
        ours = [each for each in givers if each.item == item]
        known = dict.fromkeys(names.name(each.giver) for each in ours)
        # Givers are named only for all of it: with one unnamed, or some of it picked up, the source stays open.
        if known and None not in known and sum(each.count for each in ours) == count:
            said += " from " + " and ".join(name for name in known if name is not None)
        parts.append(said)
    return "" if not parts else f"I now have: {'; '.join(parts)}."

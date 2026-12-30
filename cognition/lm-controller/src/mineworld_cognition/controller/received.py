"""Getting an item is a change I notice (`received`, `pr-da-words-and-act.md` D-DA-3; `[controller] notice_received`).

What I hold is compared between two observations made awake, kind by kind, so every way of getting an item counts:
bought, given, picked up. No food, shop or act is named here. Who gave it is said only when a fact I perceived names them.

A gain is told once, as `telling` says; what I no longer hold by the time it would be told is not told. Asleep I notice
nothing: the comparison stays with what I last saw awake.

A shop's keeper is often an organization, whose name nobody perceives. Then a purchase names the place it was made in,
from the `sold` fact of the same purchase.
"""

from __future__ import annotations

from collections import Counter
from collections.abc import Sequence
from typing import ClassVar, Literal, Self

from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityIdField
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.controller.situation import (
    component,
    item_names,
    observer_asleep,
    whole,
)
from mineworld_cognition.controller.telling import Item, Notice, Telling, TellState
from mineworld_cognition.controller.triggers import person_of
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.nights import NEVER_ASLEEP, Nights
from mineworld_cognition.memory.render import Payload, decode
from mineworld_cognition.memory.render.economy import ItemRef, Sold

HOLDINGS = "holdings"
ITEMS_TRANSFERRED = "items-transferred"
SOLD = "sold"


class PlaceRef(Payload):
    entity: EntityIdField
    entity_type: Literal["place"]


class SoldAt(Sold):
    place: PlaceRef


class ItemsTransferred(Payload):
    """The fact as inventory states it (`systems/inventory/src/event.rs`): who gave and who got are bare ids."""

    from_: EntityIdField = Field(alias="from")
    to: EntityIdField
    item: ItemRef
    count: int


class Giver(CognitionModel):
    item: EntityIdField
    giver: EntityIdField
    count: int
    at: int
    shop: EntityIdField | None = None
    """Where I bought it, when I did."""

    def name(self, names: NameBook) -> str | None:
        """The giver's own name; for one without a name I know, the shop's."""
        own = names.name(self.giver)
        return names.name(self.shop) if own is None and self.shop is not None else own


class Gain(Item):
    """What I have got, `at` when I noticed it. Ids, names and counts only."""

    gained: dict[EntityIdField, int]
    names: dict[EntityIdField, str] = Field(default_factory=dict[EntityIdField, str])
    """The names of the gained kinds, as the place where I got them gave them."""
    givers: tuple[Giver, ...] = ()
    """Who handed me what of it."""


class ReceivedState(TellState[Gain]):
    """What a seat holds between observations for this."""

    held: dict[EntityIdField, int] | None = None
    """What I held at my last observation awake; `None` before the first, which only sets it."""
    since: int | None = None
    """When that first observation was. What was handed to me before it explains no gain."""
    handed: tuple[Giver, ...] = ()
    """Who handed me what, from the facts I perceived, until an observation as late as the fact has been read."""


class Received(Telling[ReceivedState]):
    KIND: ClassVar[Literal["received", "told"]] = "received"

    def __init__(self, state: ReceivedState | None = None) -> None:
        super().__init__(ReceivedState() if state is None else state)

    @classmethod
    def kept_as(cls, text: str | None) -> Self:
        return cls(None if text is None else ReceivedState.model_validate_json(text))

    def heard(self, facts: Sequence[PerceivedEvent], me: EntityId) -> None:
        """Remembers who handed me an item, and how many. The holdings, not these facts, say that I have it. `facts` are
        new to me: a history sent again would name people for items they never gave me now."""
        handed: list[Giver] = []
        since = self.state.since
        shops = _shops(facts, me)
        for fact in facts:
            if fact.event_type != ITEMS_TRANSFERRED or (since is not None and fact.at < since):
                continue
            body = decode(ItemsTransferred, fact)
            if body is not None and body.to == me:
                bought = (fact.at, body.from_, body.item.entity)
                handed.append(
                    Giver(
                        item=body.item.entity,
                        giver=body.from_,
                        count=body.count,
                        at=fact.at,
                        shop=shops.get(bought),
                    )
                )
        if handed:
            self._now(handed=(*self.state.handed, *handed))

    def observed(
        self, observation: Observation, names: NameBook, nights: Nights = NEVER_ASLEEP
    ) -> Notice | None:
        """What there is to tell now; `None` when nothing waits or did. I notice what I hold only when I am awake, so
        nothing here was learned in a night."""
        del nights
        if observer_asleep(observation):
            return None
        state, held, at = self.state, holdings(observation), observation.at
        before = held if state.held is None else state.held
        more = {item: count - before.get(item, 0) for item, count in held.items()}
        more = {item: count for item, count in more.items() if count > 0}
        # A fact usually runs ahead of the observation that shows its item: until then it names nobody. A hosted seat may
        # also take it in after that observation, and then it still names the giver of what waits.
        # A person who sells is no shop: the sale names only the place where we stood.
        people = {each.id for each in observation.entities if each.entity_type == "person"}
        shown = tuple(
            each.model_copy(update={"shop": None}) if each.giver in people else each
            for each in state.handed
            if each.at <= at
        )
        waiting = _gathered(
            (*state.back, *state.waiting, Gain(at=at, gained=more, givers=shown)), held
        )
        catalogue = item_names(observation)
        waiting = tuple(
            gain.model_copy(
                update={
                    "names": {
                        item: names.item(item, catalogue) or gain.names.get(item) or "an item"
                        for item in gain.gained
                    }
                }
            )
            for gain in waiting
        )
        told = "\n".join(_line(gain, held, names) for gain in waiting)
        joins = state.joins and not more
        self._now(
            held=held,
            since=at if state.since is None else state.since,
            handed=tuple(each for each in state.handed if each.at > at),
            waiting=waiting,
            told=told,
            back=(),
            joins=joins,
        )
        return Notice(told, state.told, joins) if told or state.told else None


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


def _gathered(gains: Sequence[Gain], held: dict[EntityId, int]) -> tuple[Gain, ...]:
    """What of `gains` I still hold, the oldest first: each late one by itself, and the others as one. When I hold fewer
    than I got, the older ones are the ones that are gone."""
    late = sorted((gain for gain in gains if gain.late), key=lambda gain: gain.at)
    new = [gain for gain in gains if not gain.late]
    counts = Counter[EntityId]()
    names: dict[EntityId, str] = {}
    for gain in new:
        counts.update(gain.gained)
        names |= gain.names
    whole_new = Gain(
        at=min(gain.at for gain in new),
        gained=dict(counts),
        names=names,
        givers=tuple(giver for gain in new for giver in gain.givers),
    )
    left = dict(held)
    kept: list[Gain] = []
    for gain in (whole_new, *reversed(late)):
        mine = {item: min(count, left.get(item, 0)) for item, count in gain.gained.items()}
        mine = {item: count for item, count in mine.items() if count > 0}
        for item, count in mine.items():
            left[item] -= count
        if mine:
            givers = _still_mine(gain.givers, mine)
            kept.append(gain.model_copy(update={"gained": mine, "givers": givers}))
    return tuple(reversed(kept))


def _shops(
    facts: Sequence[PerceivedEvent], me: EntityId
) -> dict[tuple[int, EntityId, EntityId], EntityId]:
    """Where I bought what, by when, from whom and which kind."""
    sales = [(fact.at, decode(SoldAt, fact)) for fact in facts if fact.event_type == SOLD]
    return {
        (at, sale.seller, sale.item.entity): sale.place.entity
        for at, sale in sales
        if sale is not None and sale.buyer == me
    }


def _still_mine(givers: Sequence[Giver], gained: dict[EntityId, int]) -> tuple[Giver, ...]:
    """The givers of what I have got and still hold. When I hold fewer than one giver handed me, that many are theirs; when
    several did, nobody can tell whose are left, so none is named. Else what I pick up later would be put down to them."""
    left: list[Giver] = []
    for item, count in gained.items():
        ours = [each for each in givers if each.item == item]
        if sum(each.count for each in ours) <= count:
            left.extend(ours)
        elif len({(each.giver, each.shop) for each in ours}) == 1:
            left.append(ours[-1].model_copy(update={"count": count}))
    return tuple(left)


def _line(gain: Gain, held: dict[EntityId, int], names: NameBook) -> str:
    """ "I now have: Bread from Everyday Mart; Soup (2 more, 3 in all)."; a late one with its time in front, as on a
    remembered line, and without what I hold in all, which is of now."""
    parts: list[str] = []
    for item, count in gain.gained.items():
        said = gain.names[item]
        if held[item] > count and not gain.late:
            said += f" ({count} more, {held[item]} in all)"
        elif count > 1:
            said += f" ({count})"
        ours = [each for each in gain.givers if each.item == item]
        known = dict.fromkeys(each.name(names) for each in ours)
        # Givers are named only for all of it: with one unnamed, or some of it picked up, the source stays open.
        if known and None not in known and sum(each.count for each in ours) == count:
            said += " from " + " and ".join(name for name in known if name is not None)
        parts.append(said)
    when = f"Day {day_number(gain.at)} {clock(gain.at)}: " if gain.late else ""
    return f"{when}I now have: {'; '.join(parts)}."

"""What somebody tells me is a change I notice (`told`, `pr-mt2b-told-occasions.md`; `[controller] notice_told`).

A fact is told to me when its owner worded it for me (`ARC-396`) and

```text
it concerns me   it names me, it names nobody (a matter of the town), or it was sent to people by name, me among them
it is news       it came after my first observation, from no request of mine, and raised no other trigger
it is told here  its kind is not in `LEFT_OUT`, and it is no part of an item changing hands, which is `received`'s
```

The line is the owner's own sentence. What my stand-in did when no model answered for me is mine too: it joins a thought,
and never raises one, or a model that does not answer would be asked again for each act of its stand-in. What was told
while I slept is told when I wake, with its time in front.
"""

from __future__ import annotations

from collections import Counter
from collections.abc import Collection, Mapping, Sequence
from types import MappingProxyType
from typing import ClassVar, Final, Literal, Self

from mineworld_sdk.wire.contract import EntitiesAudience, Observation, PerceivedEvent, Wording
from mineworld_sdk.wire.ids import EntityId, EventId, EventIdField
from pydantic import Field

from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.received import ITEMS_TRANSFERRED, SOLD
from mineworld_cognition.controller.situation import item_names, observer_asleep
from mineworld_cognition.controller.telling import Item, Notice, Telling, TellState
from mineworld_cognition.controller.triggers import body_of, person_of
from mineworld_cognition.memory.names import NameBook, one_line
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.render import worded

WHO_ACTED: Final[Mapping[str, tuple[str, ...]]] = MappingProxyType(
    {"ballot-opened": ("proposer",), "notice-published": ("notice", "publisher")}
)
"""Where the payload of a told kind names the person whose act it was. The first subject does not: a fine is about the person
fined, and their manager decided it. A kind that names nobody who acted is not here, and is told."""
OWN_ACT = "an act whose doer knows of it"
NOT_COUNTED = "worded for memory (`ARC-396`); the thoughts it would raise are not counted"
MOVED = (
    "worded so that it can be remembered; the thoughts it would raise are not counted yet (#1156)"
)
LEFT_OUT: Final[Mapping[str, str]] = MappingProxyType(
    {
        ITEMS_TRANSFERRED: "getting an item is `received`'s",
        SOLD: "getting an item is `received`'s",
        "shift-started": "the day's plan tells it, and it is not on the approved list (2026-12-24)",
        "invited-to-stay": "the thoughts it would raise have not been counted yet",
        "acquaintance-authored": "it is how the world began, and `memory` says it as it stands now (`ARC-400`)",
        "object-moved": MOVED,
        "person-shoved": MOVED,
        "listed": OWN_ACT,
        "scheduled-change-passed-over": "nothing changed: the rule already was as the schedule wanted it",
        "price-set": OWN_ACT,
        "voted": OWN_ACT,
        "withdrawn": OWN_ACT,
        "alarm-set": OWN_ACT,
        "fell-asleep": NOT_COUNTED,
        "happening-announced": NOT_COUNTED,
        "happening-began": NOT_COUNTED,
        "happening-ended": NOT_COUNTED,
        "items-consumed": OWN_ACT,
        "message-not-sent": "the refusal of my own letter; " + NOT_COUNTED,
        "message-undeliverable": NOT_COUNTED,
        "portion-used": OWN_ACT,
        "weather-changed": "it reaches the whole town at once; " + NOT_COUNTED,
        "woke": "my waking is an occasion of its own; another's is " + NOT_COUNTED,
    }
)
"""The worded kinds that are not told, and why. A kind that gets a wording is told unless it stands here; it stands here
until the thoughts it would raise have been counted (`tests/test_notice_told.py` compares both lists with the wordings)."""


class News(Item):
    event: EventIdField
    kind: str
    wording: Wording
    stand_in: bool = False
    """My stand-in's own act: it raises no thought."""
    unanswered: bool = False
    """A consult that no model answered was to tell it."""


class ToldState(TellState[News]):
    since: int | None = None
    """When my first observation was. What is older is how the world began, or how I found it."""
    mine: tuple[EventIdField, ...] = ()
    """What my accepted requests led to, until I have perceived it."""
    replaced_at: int | None = None
    """The last instant at which my stand-in acted for me."""
    counts: dict[str, dict[str, int]] = Field(default_factory=dict[str, dict[str, int]])
    """By kind: facts `told` to a model that answered, and how many times one `raised` a thought or `joined` one."""


class Told(Telling[ToldState]):
    KIND: ClassVar[Literal["received", "told"]] = "told"

    def __init__(self, state: ToldState | None = None) -> None:
        super().__init__(ToldState() if state is None else state)
        self._dated_after_s = 0

    def dated_after(self, seconds: int) -> Self:
        """A line about something more than `seconds` ago says when it was: I was not told at once (#1091)."""
        self._dated_after_s = seconds
        return self

    @classmethod
    def kept_as(cls, text: str | None) -> Self:
        return cls(None if text is None else ToldState.model_validate_json(text))

    def heard(self, facts: Sequence[PerceivedEvent], me: EntityId) -> None:
        """Takes in what of `facts`, all new to me, is told to me. An act of mine that none of my requests led to was my
        stand-in's, while no model answered or my controller was away."""
        state = self.state
        if state.since is None or not facts:
            return
        handed_over = {
            decision
            for fact in facts
            if fact.event_type in (ITEMS_TRANSFERRED, SOLD)
            and (decision := fact.provenance.controller_decision) is not None
        }
        news = tuple(
            News(
                at=fact.at,
                event=fact.id,
                kind=fact.event_type,
                wording=fact.wording,
                stand_in=fact.provenance.controller_decision is not None
                and (fact.at == state.replaced_at or _acted(fact) == me),
            )
            for fact in facts
            if fact.wording is not None
            and fact.at >= state.since
            and fact.event_type not in LEFT_OUT
            and fact.id not in state.mine
            and fact.provenance.controller_decision not in handed_over
            and _concerns(fact, me)
        )
        newest = max(event_key(fact.id) for fact in facts)
        mine = tuple(event for event in state.mine if event_key(event) > newest)
        self._now(back=(*state.back, *news), mine=mine)

    def acted(self, events: Sequence[EventId]) -> None:
        """An accepted request of mine led to `events`: I know of them, whether I have perceived them yet or not."""
        self.covered(events)
        self._now(mine=(*self.state.mine, *events))

    def covered(self, events: Collection[EventId]) -> None:
        """These facts are told by a trigger of their own."""
        state = self.state
        self._now(
            back=tuple(news for news in state.back if news.event not in events),
            waiting=tuple(news for news in state.waiting if news.event not in events),
        )

    def replaced(self, at: int) -> None:
        """No model answered at `at`, and my stand-in is asked to act there."""
        self._now(replaced_at=at)

    def observed(self, observation: Observation, names: NameBook) -> Notice | None:
        state = self.state
        if state.since is None:
            self._now(since=observation.at)
            return None
        if observer_asleep(observation):
            slept = tuple(news.model_copy(update={"late": True}) for news in state.back)
            self._now(back=slept)
            return None
        waiting = tuple(
            news.model_copy(update={"late": True})
            if observation.at - news.at > self._dated_after_s
            else news
            for news in sorted(
                (*state.back, *state.waiting), key=lambda news: event_key(news.event)
            )
        )
        kinds = item_names(observation)
        lines: list[str] = []
        for news in waiting:
            when = (
                f"Day {day_number(news.at)} {clock(news.at)}: "
                if news.late or news.stand_in
                else ""
            )
            lines.append(when + one_line(worded.read(news.wording, names, kinds).text))
        told = "\n".join(lines)
        joins = all(news.stand_in or (news.unanswered and state.joins) for news in waiting)
        self._now(back=(), waiting=waiting, told=told)
        return Notice(told, state.told, joins) if told or state.told else None

    def consulted(self, trigger: Trigger) -> None:
        before = self.state.telling
        super().consulted(trigger)
        if self.state.telling is not before:
            self._count("raised" if trigger.kind == "told" else "joined", self.state.telling)

    def ended(self, answered: bool) -> None:
        if answered:
            self._count("told", self.state.telling)
        super().ended(answered)

    def counters(self) -> dict[str, dict[str, int]]:
        """What the seat's log states, with the facts that still wait."""
        state = self.state
        waits = Counter(news.kind for news in (*state.back, *state.waiting, *state.telling))
        return {
            kind: state.counts.get(kind, {}) | ({"waits": waits[kind]} if waits[kind] else {})
            for kind in sorted({*state.counts, *waits})
        }

    def _raises(self, item: Item) -> bool:
        return isinstance(item, News) and not (item.stand_in or item.unanswered)

    def _untold(self, item: Item) -> Item:
        return item.model_copy(update={"late": True, "unanswered": True})

    def _count(self, what: str, news: Sequence[News]) -> None:
        counts = {kind: dict(each) for kind, each in self.state.counts.items()}
        for each in news:
            of_kind = counts.setdefault(each.kind, {})
            of_kind[what] = of_kind.get(what, 0) + 1
        self._now(counts=counts)


def _acted(fact: PerceivedEvent) -> EntityId | None:
    """The person whose act `fact` states, where its kind names them."""
    path = WHO_ACTED.get(fact.event_type)
    if path is None:
        return None
    body = body_of(fact)
    for step in path[:-1]:
        inner = body.get(step)
        body = inner if isinstance(inner, dict) else {}
    return person_of(body, path[-1])


def _concerns(fact: PerceivedEvent, me: EntityId) -> bool:
    """Whether a fact I perceived is about me, about nobody, or was sent to people by name, of whom I am one. What I only
    witness about others is none of these."""
    if me in fact.subjects or me in fact.participants or not fact.subjects:
        return True
    return isinstance(fact.visibility, EntitiesAudience) and me in fact.visibility.entities

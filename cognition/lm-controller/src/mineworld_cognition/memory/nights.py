"""When something was, for somebody who may have slept (G-29 D13; `ARC-408`).

I cannot know that my wage came at 03:10 when I slept through it. The world still says that it came, because it was
addressed to me, and the fact keeps its instant for the order of facts and for citations. So whatever writes the time of
a perceived fact in front of what a person reads asks here:

```text
learned awake                 Day 2 14:05:
learned between my falling    While I slept:
asleep and my waking
```

Three facts of a night keep a time, because there the person knows it:

```text
the second I woke             I was awake to it: the words that woke me, and who said them
an act of my own              somebody who gets up and walks off set out a second before the world says they woke
a line that says by itself    a talk is stated to be over after a silence, so perhaps in my sleep, and its line gives its
when it was                   first and last words: it gets no time in front, neither the prefix nor the fact's instant
```

A sleep that has not ended counts too: a person consulted in mid-sleep has no waking to look back from. Only a sleep that
closed my senses counts: where the world lets a sleeper perceive as somebody awake would, they know the time too.

The nights are a `meta` row of the seat, written with the facts they come from, as `memory.acts` is: a night is still a
night when the facts that began and ended it are forgotten, and what is remembered does not depend on how the facts were
cut into frames.
"""

from __future__ import annotations

from typing import Final, Literal

from mineworld_sdk.wire.contract import ActionCause, PerceivedEvent
from mineworld_sdk.wire.ids import EventId, EventIdField

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.render import Rendered

FELL_ASLEEP: Final = "alarm-set"
"""sleep's fact to the sleeper alone, which says that this sleep closed their senses."""
WOKE: Final = "woke"
NIGHTS_META: Final = "nights"
NIGHTS_KEPT: Final = 1000
"""The most sleeps kept, the newest: more than a year of nights and naps, which is as long as a person's record of
anything lasts (`person-memory.md`). It bounds the row, and nothing a person reads is older."""
WHILE_ASLEEP: Final = "While I slept"

type Known = Literal["time", "asleep", "said"]
"""What I know of when something was: its time, that I slept, or what its own line says."""


class Night(CognitionModel):
    """One sleep of mine that closed my senses."""

    fell: EventIdField
    woke: EventIdField | None = None
    woke_at: int | None = None
    timed: tuple[EventIdField, ...] = ()
    """What I did myself before the world said that I woke."""
    said: tuple[EventIdField, ...] = ()
    """What says by itself when it was."""

    def holds(self, event: EventId) -> bool:
        key = event_key(event)
        return event_key(self.fell) < key and (
            self.woke is None or key < event_key(self.woke) or event == self.woke
        )

    def known(self, at: int, event: EventId) -> Known:
        if event in self.said:
            return "said"
        return "time" if event in self.timed or at == self.woke_at else "asleep"


class Nights(CognitionModel):
    """My sleeps, oldest first."""

    nights: tuple[Night, ...] = ()

    @classmethod
    def load(cls, store: SeatView) -> Nights:
        """What the seat's memory holds of them; none for a home that has seen no such sleep."""
        try:
            return cls.model_validate_json(store.meta(NIGHTS_META))
        except KeyError:
            return NEVER_ASLEEP

    def known(self, at: int, event: EventId) -> Known:
        night = next((night for night in reversed(self.nights) if night.holds(event)), None)
        return "time" if night is None else night.known(at, event)

    def when(self, at: int, event: EventId) -> str | None:
        """The words for when `event` of the instant `at` was; `None` when its own line says it."""
        match self.known(at, event):
            case "time":
                return f"Day {day_number(at)} {clock(at)}"
            case "asleep":
                return WHILE_ASLEEP
            case "said":
                return None

    def told(self, at: int, event: EventId, line: str) -> str:
        """`line` with when it was in front."""
        when = self.when(at, event)
        return line if when is None else f"{when}: {line}"


NEVER_ASLEEP: Final = Nights()


class NightKeeper:
    """Keeps the nights as facts are taken in. Used inside the caller's transaction."""

    def __init__(self, store: SeatView) -> None:
        self._store = store
        self.nights = Nights.load(store)

    def awake(self, at: int, event: EventId) -> bool:
        """Whether I know the time of `event` from having been awake to it (`compress.summarize.Awake`)."""
        return self.nights.known(at, event) == "time"

    def heard(self, fact: PerceivedEvent, rendered: Rendered) -> None:
        """Takes in one new fact, in the order of facts."""
        me = self._store.me
        last = self.nights.nights[-1] if self.nights.nights else None
        asleep = last is not None and last.woke is None
        body = fact.payload.payload
        if fact.event_type == FELL_ASLEEP and me in fact.participants:
            if isinstance(body, dict) and body.get("senses_closed") is True:
                self._write((*self.nights.nights, Night(fell=fact.id)))
        elif not asleep or last is None:
            return
        elif fact.event_type == WOKE and me in fact.participants:
            self._last(last.model_copy(update={"woke": fact.id, "woke_at": fact.at}))
        elif rendered.dated:
            self._last(last.model_copy(update={"said": (*last.said, fact.id)}))
        elif _my_own_act(fact, rendered, self._store):
            self._last(last.model_copy(update={"timed": (*last.timed, fact.id)}))

    def _last(self, night: Night) -> None:
        self._write((*self.nights.nights[:-1], night))

    def _write(self, nights: tuple[Night, ...]) -> None:
        self.nights = Nights(nights=nights[-NIGHTS_KEPT:])
        self._store.set_meta(NIGHTS_META, self.nights.model_dump_json(exclude_defaults=True))


def _my_own_act(fact: PerceivedEvent, rendered: Rendered, store: SeatView) -> bool:
    """Whether a request led to the fact, and it is mine alone: what somebody else did to me asleep names them too."""
    asked = (
        isinstance(fact.caused_by, ActionCause) or fact.provenance.controller_decision is not None
    )
    return asked and rendered.mine and all(who == store.me for who in fact.participants)

"""What a seat notices beside anything else, and how it is told once (`received`, `told`).

The items wait here, not in the pending slot: until a model has answered the consult that told one, it is kept, so it is
not lost behind a person's words, with an abandoned consult or with the process.

```text
came         it waits in `back` for the next observation, which puts it into the lines
consulted    what the waiting lines say is being told; what comes meanwhile waits for lines of its own
answered     told
given back   the consult was abandoned: it waits again
unanswered   the consult ended without a model's answer: it waits, with its own time in front, and only joins the next
             thought I have, so a model that does not answer is not asked again at every observation. Once a model
             answers me again, it may raise a thought of its own
```
"""

from __future__ import annotations

from abc import ABC, abstractmethod
from typing import Any, ClassVar, Literal, NamedTuple, Self

from mineworld_sdk.wire.contract import Observation

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.nights import NEVER_ASLEEP, Nights


class Item(CognitionModel):
    """One thing to tell."""

    at: int
    late: bool = False
    """Its line says when it was: a consult that no model answered was to tell it, or I slept."""


class TellState[ItemT: Item](CognitionModel):
    """What a seat holds between observations for one kind of notice."""

    waiting: tuple[ItemT, ...] = ()
    """What `told` says, the oldest first."""
    told: str = ""
    """The lines that wait for a consult; empty when none do."""
    telling: tuple[ItemT, ...] = ()
    """What the running consult tells."""
    back: tuple[ItemT, ...] = ()
    """What came, or came back from a consult; the next observation puts it into the lines."""
    joins: bool = False
    """What waits raises no thought of its own."""


class Notice(NamedTuple):
    words: str
    """The line to tell now, or one a line; empty when what waited to be told is gone again."""
    instead_of: str
    """What it replaces, if that still waits."""
    joins: bool
    """Whether it only joins a thought that waits already."""


class Telling[StateT: TellState[Any]](ABC):
    KIND: ClassVar[Literal["received", "told"]]
    """The trigger it raises, and the row of a hosted seat's memory that holds the state; a lockstep seat has the state in
    its state file."""

    def __init__(self, state: StateT) -> None:
        self.state = state
        self._kept = state

    @abstractmethod
    def observed(
        self, observation: Observation, names: NameBook, nights: Nights = NEVER_ASLEEP
    ) -> Notice | None:
        """What there is to tell now; `None` when nothing waits or did."""

    def _raises(self, item: Item) -> bool:
        """Whether an item that came while a consult failed may raise a thought of its own."""
        return not item.late

    def _untold(self, item: Item) -> Item:
        """An item that no model was told in the consult that should have."""
        return item.model_copy(update={"late": True})

    def consulted(self, trigger: Trigger) -> None:
        """A consult begins on `trigger`: what its words hold is being told, until it is known what became of it."""
        told = self.state.told
        if told and set(told.split("\n")) <= set(trigger.words.split("\n")):
            self._now(telling=self.state.waiting, waiting=(), told="")

    def ended(self, answered: bool) -> None:
        """The consult has ended. With no model's answer, what it was to tell is late, and waits for my next thought,
        unless something else has come since: that raises one. After an answer, whatever the consult was about, what
        waits may raise a thought again: each answer allows at most one more, so this ends."""
        state = self.state
        if answered:
            self._now(telling=(), joins=False)
        elif state.telling:
            late = tuple(self._untold(item) for item in state.telling)
            new = any(self._raises(item) for item in (*state.back, *state.waiting))
            self._now(telling=(), back=(*state.back, *late), joins=not new)

    def give_back(self) -> None:
        """What a consult that never ended was to tell waits again; nothing when none was."""
        state = self.state
        if state.telling:
            self._now(telling=(), back=(*state.back, *state.telling))

    @classmethod
    def load(cls, store: SeatView) -> Self:
        """What a hosted seat last kept; the start for a home written before, or with the switch off. What a consult was
        telling when the process ended is in it, and the seat gives it back before its first turn."""
        try:
            return cls.kept_as(store.meta(cls.KIND))
        except KeyError:
            return cls.kept_as(None)

    @classmethod
    @abstractmethod
    def kept_as(cls, text: str | None) -> Self:
        """From the row `keep` wrote; from `None`, the start."""

    def keep(self, store: SeatView) -> None:
        """Writes the state to the seat's memory, when it is not what was last written there."""
        if self.state != self._kept:
            store.set_meta(self.KIND, self.state.model_dump_json())
            self._kept = self.state

    def _now(self, **changed: object) -> None:
        self.state = self.state.model_copy(update=changed)

"""Records that memory lost (#923): what a person perceived, kept apart from memory, against what memory holds.

`Perceived` is filled from the stream that the harness feeds, never from memory. S-9 asks how memory answers for an id;
an id whose record is gone reads `merged` as long as an episode covers it, and usually that is right, because detail
is meant to fade. These three rules say when it is not (S-9b):

- **Episodes.** An episode's `records` is the number of facts that it stands for: exactly the perceived ids in its range.
  A fact that never got into memory makes it too small. Merging leaves it as it is. (Chapters keep no such number.)
- **Recent.** No pass has run since the last one's trigger, so every fact from that one on is still held.
- **Keepsakes.** `consolidate` keeps the first `keepsakes` lines exchanged with each person as records, for good. The
  host's bound may remove them, so they are judged only while no pass was forced.

Each rule counts what it looked at, so a rule that saw nothing is reported and never passes. Ids are kept as numbers,
8 bytes each: the gate bounds this process's memory (S-4).
"""

from __future__ import annotations

from array import array
from bisect import bisect_left, bisect_right
from collections.abc import Iterable, Sequence
from dataclasses import dataclass, field

from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EventId

from mineworld_cognition.memory.explain import record_of
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.render.conversation import EXCHANGE_KINDS


@dataclass(frozen=True)
class Rule:
    """One rule for one person: how many episodes or facts it looked at, and those that broke it."""

    looked_at: int
    broken: tuple[str, ...] = ()


@dataclass(frozen=True)
class Losses:
    episodes: Rule
    recent: Rule
    keepsakes: Rule | None
    """`None` when a forced pass ran: the host's bound may then have removed a keepsake."""

    def rules(self) -> dict[str, Rule]:
        named = {"episodes": self.episodes, "recent": self.recent}
        return named if self.keepsakes is None else {**named, "keepsakes": self.keepsakes}


@dataclass
class Perceived:
    """One person's perceived facts, in order, as far as the rules need them."""

    me: EntityId
    keepsakes: int
    ids: array[int] = field(default_factory=lambda: array("Q"))
    recent: list[EventId] = field(default_factory=list[EventId])
    """The facts from the last pass's trigger on; all of them before the first pass."""
    lines: dict[EntityId, list[EventId]] = field(default_factory=dict[EntityId, list[EventId]])
    """The first `keepsakes` lines exchanged with each person."""
    forced: int = 0

    def add(self, facts: Iterable[PerceivedEvent]) -> None:
        for one in facts:
            self.ids.append(int(one.id))
            self.recent.append(one.id)
            others = (set(one.participants) | set(one.subjects)) - {self.me}
            if one.event_type in EXCHANGE_KINDS and len(others) == 1:
                first = self.lines.setdefault(others.pop(), [])
                if len(first) < self.keepsakes:
                    first.append(one.id)

    def passed(self, trigger: str, forced: int) -> None:
        """A pass ran when the fact under the event key `trigger` was the newest; call it after `add`."""
        self.forced += forced
        self.recent = [one for one in self.recent if int(one) >= int(trigger)]

    def between(self, first: int, last: int) -> int:
        return bisect_right(self.ids, last) - bisect_left(self.ids, first)

    def losses(self, view: SeatView) -> Losses:
        spans: Sequence[tuple[int, str, str, int]] = view.connection.execute(
            "SELECT episode, first_key, last_key, records FROM episodes WHERE seat = ? ORDER BY episode",
            (view.seat_id,),
        ).fetchall()
        wrong = tuple(
            f"episode {number}: {records} of {seen}"
            for number, first, last, records in spans
            if records != (seen := self.between(int(first), int(last)))
        )
        kept = [one for lines in self.lines.values() for one in lines]
        return Losses(
            Rule(len(spans), wrong),
            _held(view, self.recent),
            None if self.forced else _held(view, kept),
        )


def _held(view: SeatView, wanted: Sequence[EventId]) -> Rule:
    return Rule(len(wanted), tuple(one for one in wanted if record_of(view, one) is None))

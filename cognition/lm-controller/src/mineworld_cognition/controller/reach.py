"""Lines whose speaker had left before the line ended (`reply_out_of_reach`, `pr-da-words-and-act.md` D-DA-1).

"Words and go" can become a last word without a farewell: the answer the hearer decides on can no longer be said. Every
seat counts it, whether or not its own answers may hold words and an act, so that runs can be compared.

A line is judged once, by the first observation at or after its end. Its speaker is out of my reach when the world offers
no `talk` to them there, or refuses it as too far away; busy, or having closed the conversation, they are still here.
"""

from __future__ import annotations

from collections.abc import Iterable

from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EventId

from mineworld_cognition.controller.prompt import Trigger


class Reach:
    def __init__(self) -> None:
        self._open: dict[EventId, tuple[EntityId, int]] = {}
        """Lines still in flight: who speaks, and until when."""
        self._left: set[EventId] = set()
        """Lines that ended with their speaker gone, not consulted yet."""
        self._consulted: set[EventId] = set()
        """Lines consulted before they ended."""
        self.count = 0

    def heard(self, line: Trigger) -> None:
        if line.kind == "spoken_to" and line.speaker is not None and line.until is not None:
            self._open[line.event] = (line.speaker, line.until)

    def observed(self, observation: Observation) -> None:
        """Judges every line that has ended by now."""
        for event, (speaker, until) in list(self._open.items()):
            if observation.at < until:
                continue
            del self._open[event]
            left = not within_reach(observation, speaker)
            if event in self._consulted:
                self._consulted.discard(event)
                self.count += left
            elif left:
                self._left.add(event)

    def consulted(self, line: Trigger) -> None:
        """A consult begins on `line`: it counts now, or when the line ends, if its speaker is gone by then."""
        if line.event in self._left:
            self._left.discard(line.event)
            self.count += 1
        elif line.event in self._open:
            self._consulted.add(line.event)

    def left(self, waiting: Iterable[Trigger]) -> tuple[EventId, ...]:
        """Of the lines still `waiting` for a consult, those whose speaker is gone. Every other one is forgotten, since
        nothing will consult it."""
        self._left &= {line.event for line in waiting}
        return tuple(sorted(self._left, key=int))

    def restore(self, left: Iterable[EventId], lines: Iterable[Trigger], at: int) -> None:
        """What `left` said, in a new process, with the lines that had not ended at world second `at`."""
        self._left = set(left)
        for line in lines:
            if line.until is not None and line.until > at:
                self.heard(line)


def within_reach(observation: Observation, person: EntityId) -> bool:
    return any(
        offer.action_type == "talk"
        and offer.target == person
        and offer.unavailable_reason != "too_far_away"
        for offer in observation.affordances
    )

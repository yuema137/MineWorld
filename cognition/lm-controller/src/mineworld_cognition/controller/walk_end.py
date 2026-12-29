"""How my last walk ended, as the world told me (#1073).

A seat notices the end of a walk in what it sees: the walk is over, and I am somewhere. That cannot say why. The
`walk-ended` fact can, and my memory of the walk is written from it. So the line that says the walk is over takes its
words from the same fact and by the same renderer, and one page never tells one event in two ways.

Only an end that I did not choose has such words: turned away, stuck, no way found. For any other end, and when no fact
was heard, the line says what is seen.
"""

from __future__ import annotations

from collections.abc import Sequence

from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityIdField

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import decode
from mineworld_cognition.memory.render.movement import Ended, Started, walk_ended

WALK_STARTED, WALK_ENDED = "walk-started", "walk-ended"
NOT_MY_CHOICE = frozenset({"turned-away", "stalled", "no-route"})


class WalkEnd(CognitionModel):
    to: EntityIdField
    """The place I was walking to."""
    words: str
    """What I remember of it, word for word: "I got stuck on a walk"."""

    @staticmethod
    def of(end: WalkEnd | None, to: EntityId) -> str | None:
        """The words of `end`, if it is the end of a walk to `to`."""
        return None if end is None or end.to != to else end.words


def newest(
    before: WalkEnd | None,
    facts: Sequence[PerceivedEvent],
    me: EntityId,
    names: NameBook,
) -> WalkEnd | None:
    """After `facts`, which are new to me and in order. My next walk, or an end of another kind, takes the last one away."""
    end = before
    for fact in facts:
        if fact.event_type == WALK_STARTED:
            started = decode(Started, fact)
            if started is not None and started.person.entity == me:
                end = None
        elif fact.event_type == WALK_ENDED:
            ended = decode(Ended, fact)
            if ended is None or ended.person.entity != me:
                continue
            to = ended.destination.place
            end = None
            if ended.outcome in NOT_MY_CHOICE and to is not None:
                end = WalkEnd(to=to.place.entity, words=walk_ended(fact, me, names).gist)
    return end

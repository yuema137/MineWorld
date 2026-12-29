"""How my last walk ended, as the world told me (#1073).

A seat notices the end of a walk in what it sees: the walk is over, and I am somewhere. That cannot say why. The
`walk-ended` fact can, and my memory of the walk is written from it. So the line that says the walk is over takes its
words from the same fact and by the same renderer, and one page never tells an end that I did not choose in two ways.

Only an end that I did not choose has such words: turned away, stuck, no way found. For any other end, and when no fact
was heard, the line says what is seen.
"""

from __future__ import annotations

from collections.abc import Sequence

from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityIdField, EventId, EventIdField

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.render import decode
from mineworld_cognition.memory.render.movement import Ended, Started, walk_ended

WALK_STARTED, WALK_ENDED = "walk-started", "walk-ended"
NOT_MY_CHOICE = frozenset({"turned-away", "stalled", "no-route"})


class WalkEnd(CognitionModel):
    to: EntityIdField
    """The place I was walking to."""
    words: str
    """What I remember of it, word for word: "I got stuck on a walk"."""
    event: EventIdField
    """The fact that told me."""

    @staticmethod
    def of(end: WalkEnd | None, to: EntityId) -> str | None:
        """The words of `end`, if it is the end of a walk to `to`."""
        return None if end is None or end.to != to else end.words


def before(end: WalkEnd | None, events: Sequence[EventId]) -> WalkEnd | None:
    """After the world accepted my next walk, which caused `events`: an end older than they are is not that walk's. The
    facts of the new walk can come later than its answer, and later than I see it over."""
    if end is None or not events or event_key(end.event) < event_key(events[0]):
        return None
    return end


def newest(
    last: WalkEnd | None,
    facts: Sequence[PerceivedEvent],
    me: EntityId,
    names: NameBook,
) -> WalkEnd | None:
    """After `facts`, which are new to me and in order. My next walk, or an end of another kind, takes the last one away."""
    end = last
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
                end = WalkEnd(
                    to=to.place.entity, words=walk_ended(fact, me, names).gist, event=fact.id
                )
    return end

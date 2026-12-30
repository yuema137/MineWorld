"""Holding a reply until the line in flight has ended (`pr-cc-d-speaking-time.md` §4.4 "LM seats", ARC-393).

A line takes speaking time: `spoke` (schema 2) states `until`, the world second the line ends, and while a person
speaks conversation refuses a `talk` by or to them `busy` and discloses `speaking { until }` about them. The world
clears that record, and re-offers `talk`, at `until`.

The hosted seat's model decides in wall time while the line goes on in world time. A decided line (`say`, or `end`
with words) to someone who holds the floor, or while I hold it, is therefore **held until an observation's `at`
reaches the line's end** (`hold_until`, `released`): by observation time, never by wall time, so no time scale
enters (INV-CCd-3; mutant M-5). The request is then built against the newest observation, which re-offers `talk`.

The lockstep seat is consulted at one instant and cannot wait inside it, so it holds the *trigger* instead: a line
spoken to it is consulted at the first step whose `at` reaches the line's `until` (`waits`), as the run's own hosts
schedule an in-process seat's reply consult at `until` (§4.4 "In-process seats"). Nobody can answer while they are
saying a line themselves, so it also waits for the end of my own (#1189). Either way the reply is sent at
the first observation at or after the line's end.

The stale-trigger rule (#821) drops what was held (`stale`), when, since the line it answers:

- the conversation has ended: my memory holds the pair's `conversation-ended` after the line, or the observation
  shows my `talk` to them refused `conversation-closed` (the world parted us, G4); or
- the seat has done an act that takes it out of the conversation: one of `[controller] acts_after_words` was accepted
  (`MovedOn`), such as LDL's `go` home (#825).

Both are read from the store and the observation, so a resumed lockstep seat decides the same way (`ARC-383`).
"""

from __future__ import annotations

from collections.abc import Collection
from typing import Literal

from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, EventId

from mineworld_cognition.config import default_acts_after_words
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.situation import speaking_until
from mineworld_cognition.controller.triggers import Unasked, Waiting, parted
from mineworld_cognition.controller.validate import End, Proposal, Say
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.records import event_key

ENDED = "conversation-ended"

type Staleness = Literal["ended", "moved-on"]


def hold_until(proposal: Proposal, trigger: Trigger, observation: Observation) -> int | None:
    """The world second a decided line must wait for, or `None` when it may go now.

    Only a line holds: `say`, or `end` with words (a wordless farewell is never refused, CC-a D-10). It waits for
    the latest end among the line it answers (`trigger.until`, when the trigger is that person's words to me), the
    target's disclosed line in flight and my own, and only if that end is after `observation.at`."""
    target = line_to(proposal)
    if target is None:
        return None
    ends = [
        end
        for end in (
            speaking_until(observation, target),
            speaking_until(observation, observation.observer),
            trigger.until if trigger.kind == "spoken_to" and trigger.speaker == target else None,
        )
        if end is not None
    ]
    latest = max(ends, default=None)
    return latest if latest is not None and latest > observation.at else None


def line_to(proposal: Proposal) -> EntityId | None:
    """Whom a decided line is said to: a `say`, or an `end` with words; `None` for anything else."""
    if isinstance(proposal, Say) or (isinstance(proposal, End) and proposal.words):
        return proposal.to
    return None


def reference(trigger: Trigger, partner: EntityId, cursor: EventId | None) -> EventId:
    """What a held line's staleness is judged after: the line it answers, when it answers `partner`'s words to me;
    otherwise the store's cursor when the hold began (the trigger's own event without one)."""
    if trigger.kind == "spoken_to" and trigger.speaker == partner:
        return trigger.event
    return cursor or trigger.event


def released(until: int, observation: Observation) -> bool:
    """Whether `observation` is at or after the held line's end: the world's clock, never the wall's."""
    return observation.at >= until


def waits(trigger: Trigger, observation: Observation) -> bool:
    """Lockstep: whether the consult about a line spoken to me waits at this step: the line is still in flight, or I am
    saying one myself, and the world would refuse my answer until I have ended."""
    if trigger.kind != "spoken_to":
        return False
    in_flight = trigger.until is not None and trigger.until > observation.at
    return in_flight or i_am_speaking(observation)


def i_am_speaking(observation: Observation) -> bool:
    until = speaking_until(observation, observation.observer)
    return until is not None and until > observation.at


class MovedOn:
    """The store's cursor when the seat's last act of the kinds `acts` (`[controller] acts_after_words`) was accepted:
    anything held for a line at or before that cursor is stale. `None` until the seat first moves on."""

    def __init__(self, acts: Collection[ActionTypeId], after: EventId | None = None) -> None:
        self.acts = frozenset(acts)
        self.after = after
        self._unseen = self.acts - frozenset(default_acts_after_words())

    def acted(self, request: ActionRequest, accepted: bool, cursor: EventId | None) -> None:
        if accepted and request.action_type in self.acts and cursor is not None:
            self.after = cursor

    def observed(self, observation: Observation) -> None:
        if self._unseen:
            self._unseen -= {offer.action_type for offer in observation.affordances}

    @property
    def never_offered(self) -> tuple[ActionTypeId, ...]:
        """The kinds the configuration names itself that this process was never offered: a slip of the pen, or a pack
        this world does not have. A kind of the default is not one: a world without it is sound."""
        return tuple(sorted(self._unseen))

    def since(self, line: EventId) -> bool:
        """Whether the seat moved on after `line` was absorbed."""
        return self.after is not None and event_key(self.after) >= event_key(line)


def stale(
    since: EventId,
    partner: EntityId | None,
    store: SeatView,
    observation: Observation | None,
    moved: MovedOn,
) -> Staleness | None:
    """Why what is held since `since` (a line to `partner`) is no longer wanted, or `None` (#821, CC-d §4.4)."""
    if partner is not None:
        if observation is not None and parted(observation, partner):
            return "ended"
        if ended_since(store, partner, since):
            return "ended"
    if moved.since(since):
        return "moved-on"
    return None


def turn_lost(
    waiting: Waiting,
    store: SeatView,
    observation: Observation | None,
    moved: MovedOn,
    superseded: bool,
) -> Unasked | None:
    """Why a line that waited its turn (`Pending`) is not worth a consult now that its turn has come, or `None`.

    Only a line that `waited` is judged; one asked about as soon as it was heard is not. It is stale as a held line is
    (`stale`), or `superseded`: its speaker has spoken since, by the check that would drop the answer before it was
    sent. Someone merely out of reach is still asked about: I may decide to walk over (G4)."""
    if not waiting.waited:
        return None
    trigger = waiting.trigger
    return stale(trigger.event, trigger.speaker, store, observation, moved) or (
        "superseded" if superseded else None
    )


def ended_since(store: SeatView, partner: EntityId, line: EventId) -> bool:
    """Whether my memory holds a `conversation-ended` of exactly `partner` and me after `line`."""
    row = store.connection.execute(
        "SELECT 1 FROM access a JOIN fact f ON f.event_key = a.event_key "
        "WHERE a.seat = ? AND a.event_key > ? AND f.kind = ? "
        "AND EXISTS (SELECT 1 FROM fact_who w WHERE w.event_key = a.event_key AND w.entity = ?) "
        "AND NOT EXISTS (SELECT 1 FROM fact_who w WHERE w.event_key = a.event_key "
        "AND w.entity NOT IN (?, ?)) LIMIT 1",
        (store.seat_id, event_key(line), ENDED, partner, store.me, partner),
    ).fetchone()
    return row is not None

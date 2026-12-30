"""What a seat keeps of the reasons its person gave, from the act to the last time they are shown (`reasons`; D-DA-2).

```text
accepted   the world took a request: its facts get their rows (`memory.provenance`), a walk its reason
heard      an item handed to me by a fact of such an act: its reason goes with it. A walk that no consult of mine began
           ends the reason of the one before
observed   my walk is over: its end waits to be told. An item is gone: its reason goes too
ended      a model has answered the prompt that told how the walk ended: the reason is done with
```

The state survives a restart: a hosted seat has it in its memory, a lockstep seat in its state file. Reasons are written
under the home's lock, so what waits to be written is read from here first.
"""

from __future__ import annotations

from collections.abc import Sequence

from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EventId
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.daily import WALK_TO, reached_line, walk_destination
from mineworld_cognition.controller.reasons import Got, Sending, ToldReasons, Walk
from mineworld_cognition.controller.received import ITEMS_TRANSFERRED, ItemsTransferred, holdings
from mineworld_cognition.controller.situation import Situation, item_names, strong_feelings
from mineworld_cognition.controller.walk_end import WALK_STARTED, WalkEnd
from mineworld_cognition.memory import provenance
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.provenance import Chosen, Reason
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.render import decode
from mineworld_cognition.memory.render.movement import Started

REASONS_META = "reasons"
"""The row of a hosted seat's memory that holds its `ReasonsState`."""
HANDED_KEPT = 32
"""How many handings-over are remembered while the answer that explains them may still come."""


class ReasonsState(CognitionModel):
    walk: Walk | None = None
    got: tuple[Got, ...] = Field(default=())
    """The newest first, one a kind."""


class ReasonKeeper:
    def __init__(self, state: ReasonsState | None = None) -> None:
        self.state = ReasonsState() if state is None else state
        self._kept = self.state
        self._rows: dict[EventId, Chosen] = {}
        """Rows not yet written."""
        self._handed: list[tuple[EventId, EntityId, int]] = []
        """Items handed to me by facts whose act is not known to be mine: a hosted seat can perceive a fact before the
        answer that caused it."""

    # ── What happens to a reason ──────────────────────────────────────────────────────────────────

    def accepted(
        self,
        sending: Sending,
        events: Sequence[EventId],
        told: ToldReasons,
        observation: Observation,
        locale: str,
        consult: int | None,
    ) -> None:
        """The world accepted `sending`, decided on in a prompt that said `told`, and caused `events`."""
        self.ended(told, answered=True)
        felt = () if sending.speech else strong_feelings(observation, locale)
        reason = Reason(why=sending.why, felt=felt, invented=sending.invented)
        act = events[0] if events else None
        for event in events:
            self._rows[event] = Chosen(
                event=event, act=events[0], consult=consult, recalls=sending.recalls, reason=reason
            )
        to = walk_destination(sending.request)
        if sending.request.action_type == WALK_TO and to is not None:
            self._now(walk=Walk(act=act, to=to, reason=reason))
            for event in events[:-1]:
                # Setting out comes last. A fact before it ends the walk I was on, which was not what I did it for.
                self._rows[event] = self._rows[event].model_copy(update={"reason": Reason()})
        for event, item, at in self._handed:
            if event in events:
                self._got(item, events[0], reason, at)
        self._handed = [each for each in self._handed if each[0] not in events]

    def heard(self, facts: Sequence[PerceivedEvent], me: EntityId, store: SeatView) -> None:
        """`facts` are new to me: a history that is sent again would explain what I got since."""
        for fact in facts:
            if fact.event_type == ITEMS_TRANSFERRED:
                body = decode(ItemsTransferred, fact)
                if body is None or body.to != me:
                    continue
                item, row = body.item.entity, self._row(store, fact.id)
                if row is not None:
                    self._got(item, row.act, row.reason, fact.at)
                else:
                    self._handed = [*self._handed, (fact.id, item, fact.at)][-HANDED_KEPT:]
            elif fact.event_type == WALK_STARTED:
                started = decode(Started, fact)
                if started is None or started.person.entity != me:
                    continue
                walk = self.state.walk
                before = walk is not None and (
                    walk.act is None or event_key(walk.act) < event_key(fact.id)
                )
                if before and self._row(store, fact.id) is None:
                    self._now(walk=None)

    def observed(
        self,
        observation: Observation,
        situation: Situation,
        *,
        walks: bool = True,
        end: WalkEnd | None = None,
    ) -> None:
        """`walks`: the observation shows what came of my last request; one from before it shows no walk yet. `end`: how
        my last walk ended, if I was told."""
        walk, here = self.state.walk, observation.self_location
        if walks and walk is not None and not walk.ended and not situation.walking:
            place = None if here is None else here.place.entity
            line = reached_line(situation.place, place, walk.to, end)
            over = walk.model_copy(
                update={"ended": line, "arrived": place == walk.to, "at": observation.at}
            )
            self._now(walk=over if over.why() else None)
        held, names = holdings(observation), item_names(observation)
        got = tuple(
            each.model_copy(update={"name": names.get(each.item, each.name)})
            for each in self.state.got
            # An observation from before the item came does not show it yet.
            if each.item in held or observation.at <= each.at
        )
        if got != self.state.got:
            self._now(got=got)

    def reworded(self, line: str, now: str) -> None:
        """The fact of a walk's end came after I had seen that it was over: `line` becomes `now`."""
        if self.state.walk is not None and self.state.walk.ended == line:
            self._now(walk=self.state.walk.model_copy(update={"ended": now}))

    def told(self, names: NameBook) -> ToldReasons:
        """What the next prompt says."""
        walk = self.state.walk
        got = tuple(
            each.model_copy(update={"name": names.name(each.item) or each.name})
            for each in self.state.got
        )
        return ToldReasons(walk=walk if walk is not None and walk.ended else None, got=got)

    def ended(self, told: ToldReasons, *, answered: bool) -> None:
        """The consult whose prompt said `told` is over, `answered` by a model or not."""
        walk = self.state.walk
        if not answered or told.walk is None or walk is None:
            return
        # The same walk, even if its end was reworded while the model was thinking.
        if told.walk.model_copy(update={"ended": walk.ended}) == walk:
            self._now(walk=None)

    @property
    def walking_to(self) -> EntityId | None:
        """Where the walk goes whose end is still to come."""
        walk = self.state.walk
        return None if walk is None or walk.ended else walk.to

    # ── Keeping it ────────────────────────────────────────────────────────────────────────────────

    @staticmethod
    def load(store: SeatView) -> ReasonKeeper:
        """What a hosted seat last kept; nothing for a home written before, or with the switch off."""
        try:
            return ReasonKeeper(ReasonsState.model_validate_json(store.meta(REASONS_META)))
        except KeyError:
            return ReasonKeeper()

    @staticmethod
    def forget(store: SeatView) -> None:
        """For a seat that starts with the switch off: nobody watches its walks and its things from here on, so what was
        kept would be shown later for others. Under the home's lock."""
        with store.transaction() as db:
            db.execute("DELETE FROM meta WHERE seat = ? AND key = ?", (store.seat_id, REASONS_META))

    def unwritten(self, *, state: bool) -> bool:
        return bool(self._rows) or (state and self.state != self._kept)

    def write(self, store: SeatView, *, state: bool) -> None:
        """Writes the rows, and the state too where the seat's memory holds it (`state`). Under the home's lock."""
        if self._rows:
            provenance.keep(store, self._rows.values())
            self._rows = {}
        if state and self.state != self._kept:
            store.set_meta(REASONS_META, self.state.model_dump_json())
            self._kept = self.state

    def _row(self, store: SeatView, event: EventId) -> Chosen | None:
        return self._rows.get(event) or provenance.chosen(store, event)

    def _got(self, item: EntityId, act: EventId, reason: Reason, at: int) -> None:
        if reason.said("I got it", "when I got it"):
            others = tuple(each for each in self.state.got if each.item != item)
            self._now(got=(Got(item=item, act=act, reason=reason, at=at), *others))

    def _now(self, **changed: object) -> None:
        self.state = self.state.model_copy(update=changed)

"""The lockstep seat: an `lm` seat of `mineworld run --cognition`, stepped by the run (`pr-ma-3-world-day-budgets.md`
§4.4, `ARC-383`).

`python -m mineworld_cognition --lockstep --config FILE` reads the run's frames on stdin and answers on stdout
(`mineworld_sdk.wire.lockstep`). The run owns world time: it sends a seat's `step` at each of its instants and waits
until `done`. A `LockstepSeat` is the hosted `SeatRunner`'s seat without the socket and without the wall clock: the
same memory home and `absorb`, the same `detect`, `Greetings` and `upcoming`/`feeling` triggers, the same consult
inputs (`consult_inputs.prepare`), `consult()`, decision log and retention — fed only from `step` and `answer`
frames, so every memory pass is a function of the facts (§4.4 rule 4).

```text
step     absorb the perceived facts → the scheduled act due now, if any (`controller.scheduled`) → detect →
         offer the observation's triggers → the walk's next stride → one
         consult on the waiting trigger → done{handback: null, or {cause, consult} when the consult fell back or
         was refused a world-day budget: its fallback class and its decision record's number (MC-0)}
submit   the frame round trip: `submit`, then the run's `answer` (dispatched at the step's instant)
```

A line spoken to the seat is consulted at the first step whose `at` reaches the line's `until` (CC-d §4.4,
`hold.waits`): until then it waits in the slot, and it is dropped unconsulted if it went stale meanwhile (#821).

Wall time never changes a decision: no consult deadline (`NEVER`); the wall ceilings wait and a failed call is sent
again below the consult (`gateway.Lockstep`); a model that stays unavailable stops the run (`fatal`), never a
fallback. No breaker is kept: its cooldown is wall time. A `go` walks one `walk-step` per step, the walk pacer's rule
at the run's cadence. What the seat holds between steps beyond its home — the waiting trigger, the greetings, how it
last felt, its last `upcoming` ask, its daily-life triggers' state (`controller.daily`), whether it walks — is written to `<store>/<seat>.lockstep.json` before each consult and after
every step, so a resumed run continues exactly where the stopped one was (A-8); a home whose file does not match its
cursor is refused by name, never resumed into a different history.
"""

from __future__ import annotations

import asyncio
import operator
import time
from collections.abc import Awaitable, Callable
from pathlib import Path

from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import (
    Accepted,
    ActionRecord,
    ActionRequest,
    Observation,
    PerceivedEvent,
)
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, EventId, EventIdField, WorldInstanceId
from mineworld_sdk.wire.lockstep import ActionAnswer, Answer, FallbackCause, Handback, Step
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel, CompletionRequest
from mineworld_cognition.config import CognitionConfig, ControllerConfig, controller_for
from mineworld_cognition.controller import daily, fill
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.consult import (
    Cause,
    ConsultDeps,
    ConsultLimits,
    ConsultRecord,
    LayerPolicies,
    NewestState,
    consult,
    refusal_note,
)
from mineworld_cognition.controller.consult_inputs import prepare
from mineworld_cognition.controller.daily import DailyState
from mineworld_cognition.controller.deadline import NEVER, Expired
from mineworld_cognition.controller.hold import MovedOn, stale, turn_lost, waits
from mineworld_cognition.controller.homes import HeldSeat, SeatHomes
from mineworld_cognition.controller.log import (
    Counters,
    DecisionInput,
    DecisionLog,
    DecisionRecord,
    ScopeDefectRecord,
    counters_from,
)
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.scheduled import (
    ScheduledRecord,
    SeatBand,
    logged_answer,
    submitted_from_logs,
)
from mineworld_cognition.controller.seat import layer_policies
from mineworld_cognition.controller.situation import (
    WALKING_COMPONENT,
    Situation,
    learn_from,
    observer_asleep,
)
from mineworld_cognition.controller.triggers import (
    Asked,
    Felt,
    Greetings,
    GreetingsState,
    Guard,
    Pending,
    Waiting,
    body_of,
    detect,
    feeling_due,
    felt_of,
    person_of,
    upcoming_due,
)
from mineworld_cognition.errors import ConfigError
from mineworld_cognition.gateway import GateOutcome, Router
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import StoreIdentity, event_key
from mineworld_cognition.memory.render import worded
from mineworld_cognition.memory.retention.absorb import absorb
from mineworld_cognition.memory.retention.registry import PolicyRegistry
from mineworld_cognition.memory.retention.selection import DEFAULT_CHOICE, Retention, resolve
from mineworld_cognition.memory.scopes.registry import ScopeRegistry
from mineworld_cognition.memory.scopes.stack import MemoryStack, resolve_stack
from mineworld_cognition.summary_boundary import SummaryBoundaryGateway

HANDBACK_OUTCOMES = frozenset({"fell_back", "budget", "disconnected"})
"""The consult outcomes after which the run consults the seat's fallback at the same instant (§4.3)."""
FALLBACK_CLASS: dict[Cause, FallbackCause] = {
    "budget": "budget",
    "content": "content",
    "semantic": "content",
    "cap": "content",
    "disconnected": "disconnected",
    "transport": "disconnected",
    "frame": "disconnected",
    "deadline": "stale",
    "stale-streak": "stale",
}
"""The class a handback's cause is journaled under by the run (`mt-conversation.md` §8.2; MC-0 §2): the model was
asked and no usable act came of it (`content`), a cost control refused the call (`budget`), a link failed
(`disconnected`), the trigger aged out (`stale`). The precise cause stays in the decision record."""
SPOKE = "spoke"
WALK_TO = ActionTypeId("walk-to")
WALK_STEP = ActionTypeId("walk-step")
SLEEP = ActionTypeId("sleep")

type Submit = Callable[[ActionRequest], Awaitable[Answer]]
"""One `submit` frame, and the run's `answer` to it."""
type Dispatch = Callable[[ActionRequest], Awaitable[Answered | RefusedRequest]]
"""One request of the step, its answer read as the consult reads a hosted one."""


class SeatState(CognitionModel):
    """What a lockstep seat holds between steps beyond its memory home, as of the home's `cursor`."""

    world_instance: str
    cursor: EventIdField | None
    consults: int
    walking: bool
    pending: tuple[Trigger, int] | None
    greetings: GreetingsState
    felt: tuple[tuple[tuple[str, str], ...], bool] | None
    asked: tuple[int, int] | None
    last_line: dict[str, EventIdField]
    checkpoint_at: int | None = None
    daily: DailyState | None = None
    """The daily-life triggers' state (pr-lm-daily-life D-LDL-7); `None` in a file written before them, and the
    first observation then sets the baseline."""
    served_through: int | None = None
    """The instant of the last step served whole."""
    """The instant of a step stopped before its consult (the checkpoint), which a resumed run must step again."""
    moved_on: EventIdField | None = None
    """The home's cursor when the seat last set out or fell asleep (`hold.MovedOn`); absent before CC-d."""
    holding: EventIdField | None = None
    """The waiting line whose consult is held to its end (CC-d §4.4, `hold.waits`); absent when none is."""
    pending_waited: bool = Field(default=False, exclude_if=operator.not_)
    """Whether `pending` is a line that waited behind another person's (`triggers.Waiting.waited`)."""
    behind: tuple[tuple[Trigger, int], ...] = Field(default=(), exclude_if=operator.not_)
    """The lines that wait behind `pending`, in order. Both are left out when there is nothing to say, so the file of
    a seat nobody else spoke to is the one written before they existed."""


class LockstepSeat:
    """One `lm` seat stepped by the run. `open()` holds its home and says its cursor; `step()` serves one instant."""

    def __init__(
        self,
        config: CognitionConfig,
        seat: LmSeat,
        *,
        router: Router,
        homes: SeatHomes,
        store_dir: Path,
        instance: WorldInstanceId,
        entity: EntityId,
        stride_s: int,
    ) -> None:
        key = str(seat.key)
        social = config.tiers.get("social")
        gateway = router.for_tier("social")
        if social is None or gateway is None:
            raise ConfigError("tiers.social: no model is bound to the social tier")
        self._key = seat.key
        self._me = entity
        self._instance = instance
        self._stride_s = max(1, stride_s)
        self._controller: ControllerConfig = controller_for(config, key)
        self._gateway = gateway
        self._policies: LayerPolicies = layer_policies(config, key, social)
        summarize = router.for_tier("summarize")
        self._retention: Retention = resolve(
            seat.memory or DEFAULT_CHOICE,
            PolicyRegistry.installed(),
            None if summarize is None else summarize.sharing(SummaryBoundaryGateway),
            seat=seat.key,
        )
        self._stack: MemoryStack = resolve_stack(
            seat.memory or DEFAULT_CHOICE, ScopeRegistry.installed(), seat=seat.key
        )
        self._homes = homes
        self._fill = config.fill
        self._store_dir = store_dir
        self._log = DecisionLog(store_dir / f"{key}.decisions.jsonl")
        self._state_path = store_dir / f"{key}.lockstep.json"
        self._said_from = SaidFrom()
        self._held: HeldSeat | None = None
        self._store: SeatView | None = None
        self._pending = Pending(self._controller.speakers_waiting)
        self._guard = Guard(self._controller.consult_minutes * 60)
        self._greetings = Greetings()
        self._last_line: dict[EntityId, EventId] = {}
        self._felt: Felt | None = None
        self._asked: Asked | None = None
        self._daily: DailyState | None = None
        self._asleep_dropped = 0
        self._walking = False
        self._consult_count = 0
        self._records: list[DecisionRecord] = []
        self._handbacks = 0
        self._resume_at: int | None = None
        self._served_through: int | None = None
        self._stride_taken = False
        self._moved_on = MovedOn()
        self._holding: EventId | None = None
        """The waiting line whose consult waits for the line's end (CC-d §4.4): its event, while it waits."""
        self._held_replies = 0
        self._dropped_held = 0
        self._acts = seat.scheduled
        self._band: SeatBand | None = None
        """The seat's scheduled acts (`pr-scheduled-acts.md` §4.3), with what its log says this world instance
        already submitted (D-SA-1); `None` for a seat without acts."""

    @property
    def key(self) -> str:
        return str(self._key)

    # ── Opening and closing ───────────────────────────────────────────────────────────────────────

    async def open(self) -> EventId | None:
        """Holds the seat's memory home for this world instance, binds its stack, restores what it held between
        steps, and returns the home's cursor: what `ready` tells the run."""
        identity = StoreIdentity(
            world_instance=self._instance, seat=self._key, self_entity=self._me
        )
        self._store_dir.mkdir(parents=True, exist_ok=True)
        log = self._store_dir / f"{self._key}.decisions.jsonl"
        self._said_from = SaidFrom.from_logs(log, self._instance)
        if self._acts:
            self._band = SeatBand(
                acts=self._acts, submitted=submitted_from_logs(log, self._instance, self._acts)
            )
        self._held = held = await self._homes.hold(identity)
        self._store = held.view
        async with held.lock:
            held.view.home.bind_scopes(held.view, self._stack)
        self._restore(held.view.cursor())
        return held.view.cursor()

    def close(self) -> None:
        if self._store_dir.is_dir():
            self._log.counters(self._counters())
        if self._held is not None:
            self._homes.release(self._key)
            self._held = None
            self._store = None

    # ── One step ─────────────────────────────────────────────────────────────────────────────────

    async def step(self, frame: Step, submit: Submit) -> Handback | None:
        """Serves one instant; returns the handback when the run should consult the seat's fallback now."""
        store = self._store_or_raise()
        if self._already_served(frame, store):
            return None
        observation = frame.observation
        held = store.cursor()
        fresh = tuple(
            fact for fact in frame.perceived if held is None or event_key(fact.id) > event_key(held)
        )
        await self._take_in(store, frame.perceived, frame.through, observation)

        async def answered(request: ActionRequest) -> Answered | RefusedRequest:
            """The frame round trip; what the dispatch let the seat perceive is absorbed before the answer is
            read, as the hosted seat's perceived stream runs ahead of its consult."""
            answer = await submit(request)
            await self._take_in(store, answer.perceived, answer.through)
            result = answer.result
            if isinstance(result, ActionAnswer):
                reply = Answered(
                    action_id=result.action_id, result=result.result, wording=result.wording
                )
                self._moved_on.acted(request, _accepted(reply), store.cursor())
                return reply
            return RefusedRequest(code=result.code, detail=result.detail)

        # The scheduled band before the triggers (§4.3): the act due now, with no model.
        if self._band is not None:
            await self._scheduled(self._band, observation, answered)
        here = None if observation.self_location is None else observation.self_location.place
        heard_at = {fact.id: fact.at for fact in fresh}
        due = fill.due_events(fill.listed(observation, NameBook.load(store), self._fill))
        arguments = (
            fresh,
            observation.observer,
            store,
            here,
            observation.at,
            self._greetings.greeted,
            self._controller.greet_cooldown_s,
        )
        found = detect(*arguments, due_events=due) if due else detect(*arguments)
        asleep = observer_asleep(observation)
        for trigger in found:
            if trigger.kind == "arrived" and asleep:
                self._asleep_dropped += 1  # D-LDL-6: an interim measure until G-29
            elif trigger.kind == "arrived":
                self._greetings.arrived(trigger, heard_at[trigger.event])
            elif self._guard.admits(trigger, store, observation):
                self._pending.offer(trigger, heard_at[trigger.event], 0.0)
        self._offer_upcoming(store, observation)
        self._offer_feeling(store, observation)
        self._daily = daily.offer(
            self._daily,
            self._situation(store, observation),
            observation,
            self._controller,
            self._pending,
            seat=self._key,
            event=store.cursor() or EventId("0"),
            received_at=0.0,
        )
        if asleep:
            self._asleep_dropped += self._greetings.drop_waiting()
        self._greetings.offer(observation, self._pending, 0.0)

        if self._stride_taken:
            self._stride_taken = False
        else:
            await self._stride(observation, answered)
        # A checkpoint before the consult, while its trigger still waits: a model that stays unavailable stops the
        # run here (`fatal`), and the resumed run, which steps this instant again, consults the same trigger.
        self._save_state(store.cursor(), at=frame.at, checkpoint_at=frame.at)
        handback: Handback | None = None
        waiting = self._waiting_due(store, observation)
        if waiting is not None:
            record = await self._consult(observation, waiting.trigger, waiting.heard_at, answered)
            if record.outcome in HANDBACK_OUTCOMES:
                handback = Handback(cause=fallback_class(record), consult=self._consult_count)
            self._handbacks += handback is not None
        self._save_state(store.cursor(), at=frame.at)
        return handback

    def _waiting_due(self, store: SeatView, observation: Observation) -> Waiting | None:
        """The waiting trigger to consult at this step, removed from the slot, or `None` (CC-d §4.4).

        A line spoken to me that is still in flight at the step's instant stays in the slot: a consult is made at
        one instant and cannot hold its reply, so it is made at the first step whose `at` reaches the line's
        `until` — observation time, as the run's hosts schedule an in-process seat's reply. A line so held is
        dropped there, unconsulted, when it went stale meanwhile (#821, `hold.stale`): the conversation ended, or
        the seat set out or fell asleep (a scheduled act). So is a line that waited behind another person's
        (`hold.turn_lost`); a line dropped costs nothing, so the next one is looked at in the same step."""
        while (waiting := self._pending.peek()) is not None:
            trigger = waiting.trigger
            if waits(trigger, observation.at):
                if self._holding != trigger.event:
                    self._holding = trigger.event
                    self._held_replies += 1
                return None
            self._pending.take_waiting()
            held, self._holding = self._holding == trigger.event, None
            if held and stale(trigger.event, trigger.speaker, store, observation, self._moved_on):
                self._dropped_held += 1
                continue
            spoken = self._superseded(trigger)
            lost = turn_lost(waiting, store, observation, self._moved_on, spoken)
            if lost is None:
                return waiting
            self._pending.unasked[lost] += 1
        return None

    async def _scheduled(
        self, band: SeatBand, observation: Observation, answered: Dispatch
    ) -> None:
        """One scheduled act at this step, if one is due: dispatched in the step, so its answer is read before the
        step goes on and the act never waits past it."""
        fired = band.next(observation, connection=1, now=0.0)
        if fired is None:
            return
        index, request = fired
        answer = await answered(request)
        band.answered(index, considered=isinstance(answer, Answered))
        act = band.acts[index]
        self._log.scheduled(
            ScheduledRecord(
                seat=str(self._key),
                world_instance=self._instance,
                act=act.identity(),
                instant=act.instant,
                at=observation.at,
                answer=logged_answer(answer),
            )
        )

    async def _take_in(
        self,
        store: SeatView,
        facts: list[PerceivedEvent],
        through: EventId | None,
        observation: Observation | None = None,
    ) -> None:
        """One `absorb` of the step's or the answer's facts under the home's lock, its passes logged; then the
        speakers' newest lines are noted (the consult's supersession check). The step's `observation` is learned from
        first: its names and units are what the step's facts are remembered in. An answer brings none."""
        if not facts or through is None:
            return
        assert self._held is not None, "the store is held before the seat steps"
        async with self._held.lock:
            if observation is not None:
                learn_from(observation, NameBook.load(store))
            report = await absorb(store, tuple(facts), through, self._retention)
            if report.passes:
                self._log.passes(str(self._key), report.passes)
        for fact in facts:
            if fact.event_type == SPOKE:
                speaker = person_of(body_of(fact), "speaker")
                if speaker is not None:
                    self._last_line[speaker] = fact.id

    def _situation(self, store: SeatView, observation: Observation) -> Situation:
        return Situation.of(
            observation,
            NameBook.load(store),
            stride_s=self._stride_s,
            locale=self._controller.locale,
        )

    def _offer_upcoming(self, store: SeatView, observation: Observation) -> None:
        """As the hosted seat's `_offer_upcoming`, at the step's observation."""
        situation = self._situation(store, observation)
        here = None if observation.self_location is None else observation.self_location.place.entity
        if not upcoming_due(
            situation.next,
            here,
            situation.walking,
            observation.at,
            self._controller.horizon_minutes * 60,
            self._controller.reask_minutes * 60,
            self._asked,
        ):
            return
        assert situation.next is not None
        self._asked = Asked(from_at=situation.next.from_at, at=observation.at)
        event = store.cursor() or EventId("0")
        trigger = Trigger(event=event, kind="upcoming", speaker=None, words="")
        self._pending.offer(trigger, observation.at, 0.0)

    def _offer_feeling(self, store: SeatView, observation: Observation) -> None:
        """As the hosted seat's `_offer_feeling`, at the step's observation."""
        if not self._controller.feeling:
            return
        now = felt_of(self._situation(store, observation))
        words = feeling_due(now, self._felt)
        self._felt = now
        if words is None:
            return
        event = store.cursor() or EventId("0")
        trigger = Trigger(event=event, kind="feeling", speaker=None, words=words)
        self._pending.offer(trigger, observation.at, 0.0)

    async def _stride(self, observation: Observation, answered: Dispatch) -> None:
        """The walk's next stride, once per step while my own walk is disclosed: the pacer's rule (`walk-step`
        while the `walking` record is mine) at the run's cadence instead of one per wall second."""
        if not self._walking:
            return
        me = next((e for e in observation.entities if e.id == observation.observer), None)
        if me is None or not any(c.component_type == WALKING_COMPONENT for c in me.components):
            self._walking = False
            return
        request = ActionRequest(
            actor=observation.observer,
            action_type=WALK_STEP,
            target=None,
            payload=ActionRecord(action_type=WALK_STEP, payload={}),
        )
        answer = await answered(request)
        self._walking = _accepted(answer)

    # ── One consult ───────────────────────────────────────────────────────────────────────────────

    async def _consult(
        self, observation: Observation, trigger: Trigger, heard_at: int, answered: Dispatch
    ) -> ConsultRecord:
        store = self._store_or_raise()
        prepared = prepare(
            seat=self._key,
            store=store,
            stack=self._stack,
            controller=self._controller,
            fill_config=self._fill,
            said_from=self._said_from,
            observation=observation,
            trigger=trigger,
            heard_at=heard_at,
            stride_s=self._stride_s,
        )
        for defect in prepared.defects:
            self._log.scope_defect(
                ScopeDefectRecord(
                    seat=str(self._key),
                    consult=self._consult_count + 1,
                    scope=defect.scope,
                    error=defect.error,
                )
            )
        answers: list[str] = []
        said: list[EventId] = []

        async def submit(request: ActionRequest) -> Answered | RefusedRequest | Expired:
            walk = request.action_type == WALK_TO
            if walk or request.action_type == SLEEP:
                self._walking = False
            answer = await answered(request)
            answers.append(_answer_kind(answer))
            if isinstance(answer, Answered) and isinstance(answer.result, Accepted):
                said.extend(answer.result.accepted.events)
            if walk and _accepted(answer):
                self._walking = True
                self._daily = daily.armed(self._daily, request)
            return answer

        world_at = prepared.world_at

        async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
            return await self._gateway.complete(
                self._key,
                request,
                timeout_s=timeout,
                world_at=world_at,
                world_instance=self._instance,
            )

        def newest() -> NewestState:
            return NewestState(
                situation=self._situation(store, observation), observation=observation
            )

        record = await consult(
            prepared.consult,
            ConsultDeps(
                ask=ask,
                newest=newest,
                current=lambda: not self._superseded(trigger),
                submit=submit,
                # Wall time, never world time: no deadline is measured on it (`NEVER`, §4.4 rule 1), and a
                # retry's jitter is a real wall sleep while the run waits.
                clock=time.monotonic,
                sleep=asyncio.sleep,
                policies=self._policies,
                limits=ConsultLimits(expiry=NEVER, max_calls=self._controller.max_calls),
                affordable=lambda request: self._gateway.affords(
                    self._key, request, world_at=world_at, world_instance=self._instance
                ),
                refusal=lambda answer: refusal_note(
                    answer, lambda wording: worded.read(wording, NameBook.load(store)).text
                ),
            ),
        )
        self._daily = daily.consulted(self._daily, observation.at)
        self._account(prepared.decision, record, tuple(answers), tuple(said))
        return record

    def _superseded(self, trigger: Trigger) -> bool:
        if trigger.speaker is None:
            return False
        last = self._last_line.get(trigger.speaker)
        return last is not None and event_key(last) > event_key(trigger.event)

    def _account(
        self,
        inputs: DecisionInput,
        record: ConsultRecord,
        answers: tuple[str, ...],
        said: tuple[EventId, ...],
    ) -> None:
        self._consult_count += 1
        decision = DecisionRecord(
            seat=str(self._key),
            consult=self._consult_count,
            input=inputs,
            record=record,
            answers=answers,
            said=said,
            world_instance=self._instance,
        )
        self._log.append(decision)
        self._said_from.add(decision)
        self._records.append(decision)
        if self._consult_count % 50 == 0:
            self._log.counters(self._counters())

    def _counters(self) -> Counters:
        return counters_from(self._records).model_copy(
            update={
                "handbacks": self._handbacks,
                "asleep_dropped": self._asleep_dropped,
                "held_replies": self._held_replies,
                "dropped_held": self._dropped_held,
            }
            | self._pending.counts()
            | self._guard.counts()
        )

    def _store_or_raise(self) -> SeatView:
        if self._store is None:
            raise RuntimeError("the store is opened before the seat steps")
        return self._store

    # ── What the seat holds between steps ─────────────────────────────────────────────────────────

    def _already_served(self, frame: Step, store: SeatView) -> bool:
        """After a resume, whether this instant was served by the stopped process. `run` resumes from its save's last
        journaled instant, so it may step again instants after it that recorded nothing: those the state file says
        were served are answered `done` and change nothing, as they changed nothing the first time. The instant a
        consult was stopped at (`checkpoint_at`) is served again from the checkpoint. A later instant first, or a
        skipped instant that brings facts the home has not absorbed, would continue another history: refused."""
        served, checkpoint = self._served_through, self._resume_at
        if served is None and checkpoint is None:
            return False
        at = frame.at
        if checkpoint is not None and at > checkpoint:
            raise SeatStateUnavailable(self._key, self._state_path, at, stopped_at=checkpoint)
        if (checkpoint is not None and at == checkpoint) or (served is not None and at > served):
            # The checkpoint was written after the instant's stride: its walk-step, if any, is journaled already.
            self._stride_taken = checkpoint is not None and at == checkpoint
            self._served_through, self._resume_at = None, None
            return False
        held = store.cursor()
        if any(held is None or event_key(fact.id) > event_key(held) for fact in frame.perceived):
            raise SeatStateUnavailable(
                self._key, self._state_path, at, stopped_at=checkpoint or served
            )
        return True

    def _save_state(
        self, cursor: EventId | None, *, at: int, checkpoint_at: int | None = None
    ) -> None:
        held = self._pending.held()
        state = SeatState(
            world_instance=str(self._instance),
            cursor=cursor,
            consults=self._consult_count,
            walking=self._walking,
            pending=(held[0].trigger, held[0].heard_at) if held else None,
            greetings=self._greetings.snapshot(),
            felt=None if self._felt is None else (self._felt.pairs, self._felt.asleep),
            asked=None if self._asked is None else (self._asked.from_at, self._asked.at),
            daily=self._daily,
            last_line={str(speaker): line for speaker, line in self._last_line.items()},
            checkpoint_at=checkpoint_at,
            served_through=None if checkpoint_at is not None else at,
            moved_on=self._moved_on.after,
            holding=self._holding,
            pending_waited=bool(held) and held[0].waited,
            behind=tuple((line.trigger, line.heard_at) for line in held[1:]),
        )
        partial = self._state_path.with_suffix(".json.partial")
        partial.write_text(state.model_dump_json(), encoding="utf-8")
        partial.replace(self._state_path)

    def _restore(self, cursor: EventId | None) -> None:
        """What the seat held at its home's cursor. A fresh home (no cursor) starts with nothing held. A home with a
        cursor needs the file of this world written at that cursor: a file that is missing, unreadable, of another
        world or of another cursor (a stop between the home's write and the file's) would make the resumed history
        differ from an uninterrupted one in silence, so it is refused by name (`SeatStateUnavailable`)."""
        if cursor is None:
            return
        state: SeatState | None = None
        try:
            state = SeatState.model_validate_json(self._state_path.read_text(encoding="utf-8"))
        except (OSError, ValueError):
            state = None
        if state is None or state.world_instance != str(self._instance) or state.cursor != cursor:
            raise SeatStateUnavailable(self._key, self._state_path, cursor)
        self._consult_count = state.consults
        self._walking = state.walking
        if state.pending is not None:
            first = Waiting(*state.pending, 0.0, waited=state.pending_waited)
            behind = (Waiting(*line, 0.0, waited=True) for line in state.behind)
            self._pending.restore([first, *behind])
        self._greetings = Greetings.restored(state.greetings)
        self._felt = None if state.felt is None else Felt(pairs=state.felt[0], asleep=state.felt[1])
        self._asked = (
            None if state.asked is None else Asked(from_at=state.asked[0], at=state.asked[1])
        )
        self._last_line = {EntityId(speaker): line for speaker, line in state.last_line.items()}
        self._daily = state.daily
        self._resume_at = state.checkpoint_at
        self._served_through = state.served_through
        self._moved_on = MovedOn(state.moved_on)
        self._holding = state.holding


def fallback_class(record: ConsultRecord) -> FallbackCause:
    """The class of a handed-back consult's cause (`FALLBACK_CLASS`). A record without a cause takes its outcome's
    class; any other handback without one is a defect of the consult engine and stops the process, never a guess."""
    if record.cause is not None:
        return FALLBACK_CLASS[record.cause]
    if record.outcome == "budget" or record.outcome == "disconnected":
        return record.outcome
    raise ValueError(f"a handed-back consult with outcome {record.outcome!r} names no cause")


def _accepted(answer: Answered | RefusedRequest) -> bool:
    return isinstance(answer, Answered) and isinstance(answer.result, Accepted)


def _answer_kind(answer: Answered | RefusedRequest) -> str:
    if isinstance(answer, RefusedRequest):
        return f"refused:{answer.code}"
    if isinstance(answer.result, Accepted):
        return "accepted"
    return "unavailable" if answer.result == "unavailable" else "rejected"


class SeatStateUnavailable(ConfigError):
    """A memory home with a cursor whose between-steps state is not the one written at that cursor."""

    def __init__(
        self, seat: object, path: Path, cursor: EventId | int, *, stopped_at: int | None = None
    ) -> None:
        if stopped_at is not None:
            super().__init__(
                f"seat {seat}: {path} holds the seat as served through world second {stopped_at} (or stopped before "
                f"a consult there), but the resumed run stepped it at {cursor} out of that order or with facts its "
                "memory has not absorbed. "
                "Resuming would not continue the same history. Delete this world's memory home and the file to go on "
                "with a rebuilt memory, knowing the history may then differ"
            )
            return
        super().__init__(
            f"seat {seat}: {path} does not hold the seat's state at its memory home's cursor (fact {cursor}): it is "
            "missing, unreadable, of another world, or one step behind after a stop between the two writes. "
            "Resuming would not continue the same history. To go on anyway, delete this world's memory home "
            "(<store>/<instance>/) and the file: the seat rebuilds its memory from the perceived stream, and the "
            "resumed history may then differ from an uninterrupted one"
        )

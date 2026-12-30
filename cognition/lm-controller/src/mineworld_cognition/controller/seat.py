"""The LM seat runner: one seat's lifecycle and its state machine (pr-s10-p6 §§5.8, 5.9, 5.10; C11).

A `SeatRunner` joins one `lm` seat of the decision file as a protocol client (`ARC-56`) and keeps it. Three tasks
serve a joined seat: `_ingest` absorbs every perceived batch into the store and only then detects triggers (I-P6-6);
`_watch` keeps the newest observation and rewrites the resume secret when the connection number grows; `_consults`
runs one consult at a time on the pending trigger. A seat with scheduled acts has a fourth, `_scheduled`: at each
observation the band's due act is submitted, with no model (`controller.scheduled`, `pr-scheduled-acts.md` §4.3).
The runner never writes world state and never builds a backend:
every model call goes through the router's social gateway, every submit through the seat.

Handback (§5.8): a consult that fell back, a budget refusal, a disconnect, or an open breaker hands the seat back by
`leave`, and only when the welcome said `took_over: "hosted"`; otherwise the seat stands and sends nothing for that
consult (F-P6-3). A handback deletes the resume secret — only when the server confirmed the `leave`; an unconfirmed
one keeps it and is counted (#709) — waits `handback_s` (or the breaker's cooldown, if longer), and
rejoins with the store's cursor. A killed process sends no `leave` (F-P6-4): it rejoins inside the hold with its
persisted secret (§5.10).

Leaving early (`pr-le-leave-early.md` §0.4, LE-c): `_watch` also offers the `upcoming` trigger when a punctual
next part comes within the horizon (`triggers.upcoming_due`). A `go` choice asks `walk-to` once; the world walks
it, a stride a world second (`ARC-391`), and nothing here steps it. Nothing walks the seat unless the model chose
`go`.
"""

from __future__ import annotations

import asyncio
import sys
from collections.abc import Awaitable, Callable, Coroutine, Mapping
from functools import partial
from pathlib import Path
from typing import Any, Literal

from mineworld_sdk.errors import MineWorldError
from mineworld_sdk.reconnect import AnswerLost, NotConnected, ReconnectPolicy, SeatLost
from mineworld_sdk.resuming import Connector, LeaveOutcome, ResumingSeat, Seen
from mineworld_sdk.session import TRANSPORT_FAILURES, Answered, RefusedRequest
from mineworld_sdk.wire.contract import (
    Accepted,
    ActionRequest,
    Observation,
    PerceivedEvent,
    PlaceId,
)
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import ActionId, EntityId, EventId

from mineworld_cognition.backend.model import CompletionRequest
from mineworld_cognition.config import (
    CognitionConfig,
    ControllerConfig,
    Layer,
    LayerConfig,
    controller_for,
    layer_policy,
)
from mineworld_cognition.controller import daily, fill, resume_file, walk_end
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.breaker import BreakerRegistry, CircuitBreaker
from mineworld_cognition.controller.consult import (
    STALE_STREAK,
    UNSAID,
    ConsultDeps,
    ConsultLimits,
    ConsultRecord,
    LayerPolicies,
    NewestState,
    breaker_outcome,
    refusal_note,
    stale_streak_record,
)
from mineworld_cognition.controller.consult_inputs import prepare
from mineworld_cognition.controller.daily import DailyState
from mineworld_cognition.controller.deadline import NEVER, Expired, Expiry, before, send_locked
from mineworld_cognition.controller.held_act import (
    NOT_OPEN,
    SOMETHING_ELSE,
    TOO_LATE,
    HeldAct,
    HeldActRecord,
    HeldActs,
    Lapsed,
    due,
)
from mineworld_cognition.controller.hold import (
    MovedOn,
    hold_until,
    line_to,
    reference,
    released,
    stale,
    turn_lost,
)
from mineworld_cognition.controller.homes import HeldSeat, SeatHomes
from mineworld_cognition.controller.log import (
    MIB,
    Counters,
    DecisionInput,
    DecisionLog,
    DecisionRecord,
    ScopeChangeRecord,
    ScopeDefectRecord,
    UnaskedRecord,
    counters_from,
)
from mineworld_cognition.controller.parts import decide, unmet_after, was_answered
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.reach import Reach
from mineworld_cognition.controller.reason_keeper import ReasonKeeper
from mineworld_cognition.controller.reasons import Sending, ToldReasons
from mineworld_cognition.controller.received import Received
from mineworld_cognition.controller.retry import BoundRetry, RetryRegistry
from mineworld_cognition.controller.scheduled import (
    SCHEDULED_ANSWER_S,
    ScheduledRecord,
    SeatBand,
    logged_answer,
    submitted_from_logs,
)
from mineworld_cognition.controller.situation import Situation, observer_asleep
from mineworld_cognition.controller.telling import Telling
from mineworld_cognition.controller.told import Told
from mineworld_cognition.controller.triggers import (
    Asked,
    Felt,
    Greetings,
    Guard,
    NotAnswered,
    Pending,
    body_of,
    cancel_until_done,
    detect,
    feeling_due,
    felt_of,
    line_until,
    person_of,
    upcoming_due,
)
from mineworld_cognition.controller.validate import Proposal
from mineworld_cognition.controller.walk_end import WalkEnd
from mineworld_cognition.errors import ConfigError
from mineworld_cognition.gateway import GateOutcome, Router
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.home.errors import HolderInvariantBroken
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import StoreIdentity, event_key
from mineworld_cognition.memory.render import worded
from mineworld_cognition.memory.retention.absorb import absorb
from mineworld_cognition.memory.retention.registry import PolicyRegistry
from mineworld_cognition.memory.retention.selection import DEFAULT_CHOICE, Retention, resolve
from mineworld_cognition.memory.scopes.host import accounted
from mineworld_cognition.memory.scopes.registry import ScopeRegistry
from mineworld_cognition.memory.scopes.stack import MemoryStack, resolve_stack
from mineworld_cognition.summary_boundary import SummaryBoundaryGateway

type Clock = Callable[[], float]
"""Monotonic wall seconds: the consult deadline, the breaker's cooldown and the handback wait."""
type Sleep = Callable[[float], Awaitable[None]]

FALLBACK_OUTCOMES = frozenset({"fell_back", "budget", "disconnected"})
"""The consult outcomes that hand the seat back (§5.8)."""
SEAT_CHANGED = frozenset({"taken_over", "seat_occupied"})
"""The losses after which the runner waits `seat_retry_s` and joins again (§5.8)."""
SPOKE = "spoke"
STOP_LEAVE_S = 5
"""The bound of a shutdown's `leave` (§5.16: every seat leaves within 5 s on Ctrl-C)."""


class _StoreCursor:
    """The cursor a join presents: the store's, once the store is open (the first join of a process has none,
    because the store's identity is known only from its first welcome; D-P6b-15)."""

    def __init__(self) -> None:
        self.store: SeatView | None = None

    def cursor(self) -> EventId | None:
        return None if self.store is None else self.store.cursor()


class SeatRunner:
    """Joins one `lm` seat and drives it until it is lost. `run()` returns when the seat ends for us, and raises the
    `SeatLost` that ends it for good."""

    def __init__(
        self,
        config: CognitionConfig,
        seat: LmSeat,
        *,
        router: Router,
        connector: Connector,
        invite: Invite,
        nickname: str,
        store_dir: Path,
        homes: SeatHomes,
        clock: Clock,
        sleep: Sleep,
    ) -> None:
        key = str(seat.key)
        social = config.tiers.get("social")
        gateway = router.for_tier("social")
        if social is None or gateway is None:
            raise ConfigError("tiers.social: no model is bound to the social tier")
        self._key = seat.key
        self._controller: ControllerConfig = controller_for(config, key)
        self._gateway = gateway
        retry = RetryRegistry.installed()
        self._policies = LayerPolicies(
            transport=_bind(retry, config, key, social, "transport"),
            content=_bind(retry, config, key, social, "content"),
            semantic=_bind(retry, config, key, social, "semantic"),
        )
        breaker_config = config.breaker or LayerConfig(policy="failure-rate", parameters={})
        self._breaker: CircuitBreaker = (
            BreakerRegistry.installed()
            .bind(breaker_config.policy, dict(breaker_config.parameters), "breaker")
            .create()
        )
        # R-P6-FGc-1 (D-P6b-36): an assisted policy asks the `summarize` tier through FG-c's boundary, so a
        # replay's missing recording stops the pass as `SummaryUnavailable`. No `summarize` model: the
        # policy's no-model fallback decides every group. A plain policy ignores the gateway.
        summarize = router.for_tier("summarize")
        self._retention: Retention = resolve(
            seat.memory or DEFAULT_CHOICE,
            PolicyRegistry.installed(),
            None if summarize is None else summarize.sharing(SummaryBoundaryGateway),
            seat=seat.key,
        )
        # pr-s28c §5.8: the seat's memory stack, resolved once beside its retention; a refusal stops the seat
        # before it plays, as a policy refusal does.
        self._stack: MemoryStack = resolve_stack(
            seat.memory or DEFAULT_CHOICE, ScopeRegistry.installed(), seat=seat.key
        )
        self._connector = connector
        self._invite = invite
        self._nickname = nickname
        self._clock = clock
        self._sleep = sleep
        self._store_dir = store_dir
        # pr-s28f §5.4: the memory file is the process's `SeatHomes`'; resume files and decision logs stay here.
        self._homes = homes
        self._verify = config.memory.verify
        self._fill = config.fill
        self._resume_path = store_dir / f"{key}.resume"
        self._took_hosted = False
        """Whether a welcome in this runner's life said `took_over: "hosted"`: the seat's default is its in-server controller."""
        self._retry_leave = False
        """Set when a handback's `leave` was not confirmed: the next join gives the re-taken seat back once more (D1)."""
        self._log = DecisionLog(
            store_dir / f"{key}.decisions.jsonl", self._controller.decision_log_mib * MIB
        )
        self._said_from = SaidFrom()
        """Built from the log once the welcome names the world instance (`_hold_store`); empty until then."""
        self._cursor = _StoreCursor()
        self._held: HeldSeat | None = None
        self._store: SeatView | None = None
        self._pending = Pending(self._controller.speakers_waiting, self._unanswered)
        self._guard = Guard(self._controller.consult_minutes * 60, self._unanswered)
        self._stale_streak = 0
        """Consecutive `stale` consults (#821); any other consult resets it."""
        self._newest: Seen | None = None
        self._observed = asyncio.Event()
        self._written: int | None = None
        self._greetings = Greetings()
        self._last_line: dict[EntityId, EventId] = {}
        self._consult_count = 0
        self._records: list[DecisionRecord] = []
        self._runner_counts = dict.fromkeys(
            (
                "breaker_trips",
                "stale_triggers",
                "handbacks",
                "unconfirmed_leaves",
                "scope_defects",
                "held_replies",
                "dropped_held",
                "asleep_dropped",
            ),
            0,
        )
        self._moved_on = MovedOn(self._controller.acts_after_words)
        """When the seat last set out or fell asleep (`hold.MovedOn`): what a held line is judged stale against."""
        self._reach = Reach()
        self._received: Received | None = None
        self._reasons: ReasonKeeper | None = None
        self._working: set[asyncio.Task[Any]] = set()
        """Requests whose answer is awaited whatever becomes of their consult (`_send_for`), and writes of reasons."""
        self._work_failed: BaseException | None = None
        self._told: Told | None = None
        self._unmet: tuple[str, ...] = ()
        """What of the last decision did not happen, for the next prompt to say once (`parts.unmet_after`)."""
        self._asked: Asked | None = None
        self._walk_end: WalkEnd | None = None
        self._daily: DailyState | None = None
        """The daily-life triggers' state (pr-lm-daily-life D-LDL-7), in process memory as `_asked` is."""
        self._felt: Felt | None = None
        """How I felt at the newest observation the `feeling` trigger compared (S35 N-e)."""
        self._held_acts = HeldActs(self._held_act_over)
        self._my_line: tuple[EventId, int | None] | None = None
        """My newest line, and when it ends."""
        self._absorbed = asyncio.Event()
        """Set after each batch of facts: `_line_ends` waits on it."""
        self._submit_lock = asyncio.Lock()
        self._last_action: tuple[int, ActionId] | None = None
        self._acts = seat.scheduled
        self._band: SeatBand | None = None
        """The seat's scheduled acts (`pr-scheduled-acts.md` §4.3): built once the welcome names the world instance,
        with what the log says this instance already submitted (D-SA-1); `None` for a seat without acts."""

    async def run(self) -> None:
        try:
            while await self._join_and_serve() == "handback":
                await self._sleep(self._handback_wait())
        finally:
            self._close()

    # ── Joining ───────────────────────────────────────────────────────────────────────────────────

    async def _join_and_serve(self) -> Literal["handback", "ended"]:
        seat = await self._joined()
        retry, self._retry_leave = self._retry_leave, False
        if retry and seat.welcome.took_over == "held":
            # The handback's `leave` was not confirmed and the re-take found the seat held for this runner: its
            # fallback never drove (#709, D1). Given back once more, so the fallback really drives for a handback
            # period. Once per handback: a second unconfirmed `leave` is kept, counted and said, and the seat is
            # served again — never a loop. A `hosted` re-take means the first `leave` did reach the server (only its
            # `closing` was lost): the handback happened, and a second one would only idle the seat again.
            left = await seat.leave()
            self._give_back(left)
            if left != "unconfirmed":
                return "handback"
            print(
                f"[cognition] {self._key}: the world did not confirm giving the seat back, twice; serving it again",
                file=sys.stderr,
                flush=True,
            )
            seat = await self._joined()
        return await self._serve(seat)

    async def _joined(self) -> ResumingSeat:
        """A joined seat, its store held and its secret written: joins again at `seat_retry_s` while another client
        holds the seat (§5.8), and refuses a seat the welcome does not list (D-P6b-21)."""
        while True:
            try:
                seat = await self._open()
            except SeatLost as lost:
                if lost.reason not in SEAT_CHANGED:
                    raise
                resume_file.delete(self._resume_path)
                await self._sleep(float(self._controller.seat_retry_s))
                continue
            break
        if self._key not in seat.welcome.world.seats:
            await seat.detach()
            raise ConfigError(
                f"seat {self._key}: the decision file names an lm seat the world does not have "
                "(the welcome's seats; D-P6b-21)"
            )
        await self._hold_store(seat)
        self._persist(seat)
        return seat

    async def _open(self) -> ResumingSeat:
        """One join, retried while the socket cannot be opened, with delays capped at `seat_retry_s`."""
        delay = 1.0
        while True:
            try:
                return await ResumingSeat.open(
                    self._connector,
                    seat=self._key,
                    invite=self._invite,
                    nickname=self._nickname,
                    cursor=self._cursor,
                    take_over=False,
                    resume=resume_file.read(self._resume_path),
                    policy=ReconnectPolicy(),
                    sleep=self._sleep,
                    clock=self._clock,
                )
            except TRANSPORT_FAILURES:
                await self._sleep(min(delay, float(self._controller.seat_retry_s)))
                delay *= 2

    async def _hold_store(self, seat: ResumingSeat) -> SeatView:
        """The seat's memory, held once from the process's homes (pr-s28f §5.5): the home of its world instance
        under `sharing = "home"`, a file of its own under `"none"`. The instance is known only from a welcome
        (F-S28f-2)."""
        if self._store is None:
            identity = StoreIdentity(
                world_instance=seat.instance, seat=self._key, self_entity=seat.observer
            )
            self._store_dir.mkdir(parents=True, exist_ok=True)
            # §11.20, red team 565-attrA: what my lines rested on, from this world instance's records only.
            self._said_from = SaidFrom.from_logs(
                self._store_dir / f"{self._key}.decisions.jsonl", seat.instance
            )
            if self._acts:
                log = self._store_dir / f"{self._key}.decisions.jsonl"
                self._band = SeatBand(
                    acts=self._acts,
                    submitted=submitted_from_logs(log, seat.instance, self._acts),
                )
            self._held = held = await self._homes.hold(identity)
            self._store = held.view
            if self._controller.notice_received:
                self._received = Received.load(held.view)
            if self._controller.keep_reasons:
                self._reasons = ReasonKeeper.load(held.view)
            if self._controller.notice_told:
                self._told = Told.load(held.view)
            self._held_acts.load(held.view)
            # pr-s28d §5.9: the stack decides which scope rows the seat has; a change is logged once. Binding
            # writes, so it runs under the home's write lock (pr-s28f F-S28f-1).
            async with held.lock:
                synced = held.view.home.bind_scopes(held.view, self._stack)
                if self._reasons is None:
                    ReasonKeeper.forget(held.view)
            if synced.changed():
                self._log.scope_change(
                    ScopeChangeRecord(
                        seat=str(self._key),
                        added=synced.added,
                        removed=synced.removed,
                        rebuilt_rows=synced.rebuilt_rows,
                    )
                )
            self._cursor.store = self._store
        return self._store

    def _reflects_last(self) -> bool:
        """Whether the newest observation reflects my last request (its `acted_through`): one from before an
        accepted `go` shows no walk yet and would read as the walk's end (`reached`, D-LDL-7)."""
        seen = self._newest
        if seen is None:
            return False
        last = self._last_action
        if last is not None and last[0] == seen.connection:
            through = seen.frame.acted_through
            return through is not None and int(through) >= int(last[1])
        return True

    def _persist(self, seat: ResumingSeat) -> None:
        """Writes the current connection's secret (§5.10), and records which connection it belongs to."""
        secret = seat.welcome.resume
        if secret is None:
            resume_file.delete(self._resume_path)
        else:
            resume_file.write(self._resume_path, secret)
        self._written = seat.connection
        if seat.welcome.took_over == "hosted":
            self._took_hosted = True

    def _hosted_here(self, seat: ResumingSeat) -> bool:
        """Whether a handback has a fallback to hand to (F-P6-3): the welcome said `took_over: "hosted"`, or it said
        `"held"` because this runner re-took its own seat after an unconfirmed give-back (#709) and an earlier welcome
        in its life said `"hosted"`. A process that restarts inside the hold knows no earlier welcome and stands,
        as before (AP6-9)."""
        took_over = seat.welcome.took_over
        return took_over == "hosted" or (took_over == "held" and self._took_hosted)

    def _handback_wait(self) -> float:
        wait = float(self._controller.handback_s)
        state = self._breaker.state(self._clock())
        if state.kind == "open" and state.until_wall_s is not None:
            wait = max(wait, state.until_wall_s - self._clock())
        return wait

    # ── Serving a joined seat ─────────────────────────────────────────────────────────────────────

    async def _serve(self, seat: ResumingSeat) -> Literal["handback", "ended"]:
        store = self._store_or_raise()
        # Every `ResumingSeat` numbers its connections from 1 and every connection its frames from 1, so the last
        # frame and request of the seat I gave back would be taken for newer than this one's: I would see nothing,
        # and hold every reply, for as many frames as I had served before (#879). Until the first observation, a
        # `due` fact in the catch-up raises no consult: which facts are due is read from an observation.
        self._newest = None
        self._last_action = None
        self._observed.clear()
        if self._band is not None:
            self._band.rejoined()
        ingest = asyncio.create_task(self._ingest(seat, store))
        watch = asyncio.create_task(self._watch(seat))
        consults = asyncio.create_task(self._consults(seat))
        tasks = [ingest, watch, consults]
        if self._band is not None:
            tasks.append(asyncio.create_task(self._scheduled(seat, self._band)))
        if self._controller.words_with_act:
            tasks.append(asyncio.create_task(self._do_held_acts(seat)))
        try:
            await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
        except asyncio.CancelledError:
            await self._leave_on_stop(seat)
            raise
        finally:
            # Each until it has ended, not once (#703): `ingest` can be in a `summarize` call's connect, where one
            # cancellation was seen to be absorbed, and a stop must not wait out that call's timeout.
            await asyncio.gather(*(cancel_until_done(task) for task in tasks))
            await self._work_done()
        for task in tasks:
            error = None if task.cancelled() else task.exception()
            if error is not None:
                raise error
        if consults.cancelled() or consults.result() is not True:
            return "ended"
        # Somebody else acts for me now.
        self._lapse_held_act(TOO_LATE)
        left = await seat.leave()
        self._give_back(left)
        self._retry_leave = left == "unconfirmed"
        self._runner_counts["handbacks"] += 1
        return "handback"

    def _give_back(self, left: LeaveOutcome) -> None:
        """After a `leave` (§5.8 handback, §5.16 shutdown): a confirmed one kills the secret, so it is deleted. An
        unconfirmed one may leave the seat held for this runner (`hold_seconds`), so the secret is kept — the next
        join re-takes the held seat with it (§5.10) instead of being refused `seat_occupied` — and counted (#709)."""
        if left == "unconfirmed":
            self._runner_counts["unconfirmed_leaves"] += 1
        else:
            resume_file.delete(self._resume_path)

    async def _ingest(self, seat: ResumingSeat, store: SeatView) -> None:
        """Absorbs each batch, then detects triggers in it (R-P6-FG-1, I-P6-6), then offers them to the pending slot."""
        async for batch in seat.perceived():
            # A process's first join presents no cursor (D-P6b-15), so a restarted process is sent the world's
            # history again; the store takes it without change, and a fact it already held is no trigger: it
            # was answered, or let pass, before the restart (S10 P7 F-P7-3, the F-13 rule for an lm seat).
            held = store.cursor()
            fresh = tuple(
                fact
                for fact in batch.events
                if held is None or event_key(fact.id) > event_key(held)
            )
            if self._newest is None and any(fact.wording is not None for fact in batch.events):
                # A worded fact is live, and the server sends the first observation right after the backfill (whose
                # facts are never worded). Wait for it: `_watch` learns its units and names (`Situation.of`) before it
                # yields, and a remembered line is stored as text in what is known when it is absorbed (FR-1 B5).
                await self._observed.wait()
            await self._absorb(store, batch.events, batch.through)
            self._note_lines(batch.events, seat.observer)
            self._absorbed.set()
            self._note_walk_end(fresh, seat.observer, store)
            if self._received is not None:
                self._received.heard(fresh, seat.observer)
                self._received.keep(store)
            if self._reasons is not None:
                self._reasons.heard(fresh, seat.observer, store)
                self._keep_reasons()
            if self._told is not None:
                self._told.heard(fresh, seat.observer)
            here, now_at = self._here()
            heard_at = {fact.id: fact.at for fact in fresh}
            arguments = (
                fresh,
                seat.observer,
                store,
                here,
                now_at,
                self._greetings.greeted,
                self._controller.greet_cooldown_s,
            )
            # A seat no filler lists detects exactly as before fillers (I-d-8): no `due_events` is passed.
            due = self._due_events(store)
            found = detect(*arguments, due_events=due) if due else detect(*arguments)
            if self._told is not None:
                self._told.covered({trigger.event for trigger in found})
                self._told.keep(store)
            newest = None if self._newest is None else self._newest.frame.observation
            asleep = newest is not None and observer_asleep(newest)
            for trigger in found:
                if trigger.kind == "arrived" and asleep:
                    self._runner_counts["asleep_dropped"] += 1  # D-LDL-6, interim until G-29
                elif trigger.kind == "arrived":
                    self._greetings.arrived(trigger, heard_at[trigger.event])
                elif self._guard.admits(trigger, store, newest):
                    self._reach.heard(trigger)
                    self._pending.offer(trigger, heard_at[trigger.event], self._clock())
            if self._newest is not None:
                self._offer_greetings(self._newest.frame.observation)

    def _due_events(self, store: SeatView) -> Mapping[str, str]:
        """The fact types that raise a `due` consult now: those of the fillers the newest observation lists
        (S31-d §5.8.4). None before the first observation, and none for a seat no filler lists."""
        if self._newest is None:
            return {}
        return fill.due_events(
            fill.listed(self._newest.frame.observation, NameBook.load(store), self._fill)
        )

    async def _absorb(
        self, store: SeatView, events: tuple[PerceivedEvent, ...], through: EventId
    ) -> None:
        """One `absorb` under the home's write lock (F-S28f-1), its passes logged and, under `verify`, the
        scopes' accounts checked before the lock is released (pr-s28f §§5.5, 5.7). Trigger detection, which only
        reads, runs after the lock is released."""
        assert self._held is not None, "the store is held before the seat serves"
        async with self._held.lock:
            report = await absorb(store, events, through, self._retention)
            if report.passes:
                self._log.passes(str(self._key), report.passes)
                if self._verify != "off":
                    self._check_accounts(store)

    def _check_accounts(self, store: SeatView) -> None:
        """R-S28f-c-1 (F-S28c-16): the stack's scopes account for exactly the seat's content."""
        if accounted(store, self._stack) != store.content_size():
            raise HolderInvariantBroken(seat=self._key)

    def _note_lines(self, events: tuple[PerceivedEvent, ...], me: EntityId) -> None:
        for fact in events:
            if fact.event_type == SPOKE:
                speaker = person_of(body_of(fact), "speaker")
                if speaker is not None:
                    self._last_line[speaker] = fact.id
                if speaker == me:
                    self._my_line = (fact.id, line_until(body_of(fact)))

    def _note_walk_end(
        self, facts: tuple[PerceivedEvent, ...], me: EntityId, store: SeatView
    ) -> None:
        """Facts and observations come by two ways. When I saw the walk over before its fact was heard, what waits to be
        told was worded from what I saw, and takes the fact's words now."""
        before = self._walk_end
        end = walk_end.newest(before, facts, me, NameBook.load(store))
        self._walk_end = end
        if end is None or end == before or self._newest is None:
            return
        here, place = self._here()[0], self._newest_state().situation.place
        at = None if here is None else here.entity
        seen, told = (daily.reached_line(place, at, end.to, each) for each in (None, end))
        self._pending.reworded(seen, told)
        if self._reasons is not None:
            self._reasons.reworded(seen, told)

    async def _watch(self, seat: ResumingSeat) -> None:
        while True:
            seen = await seat.changed(self._newest)
            if seen.connection != self._written:
                self._persist(seat)
            self._newest = seen
            self._observed.set()
            self._moved_on.observed(seen.frame.observation)
            self._reach.observed(seen.frame.observation)
            self._offer_upcoming(seen.frame.observation)
            self._offer_feeling(seen.frame.observation)
            self._note_reasons(seen.frame.observation)
            if self._store is not None and self._reflects_last():
                # Only an observation that reflects my last request: one from before an accepted `go` would read
                # as the walk's end (`reached`, D-LDL-7).
                self._daily = daily.offer(
                    self._daily,
                    self._newest_state().situation,
                    seen.frame.observation,
                    self._controller,
                    self._pending,
                    seat=self._key,
                    event=self._store.cursor() or EventId("0"),
                    received_at=self._clock(),
                    end=self._walk_end,
                )
                self._resume_walk()
            self._offer_greetings(seen.frame.observation)
            self._offer_tellings(seen.frame.observation)

    # ── The person's own reasons (`reason_keeper`) ────────────────────────────────────────────────

    def _note_reasons(self, observation: Observation) -> None:
        if self._reasons is not None and self._store is not None:
            situation = self._newest_state().situation
            self._reasons.observed(
                observation, situation, walks=self._reflects_last(), end=self._walk_end
            )
        self._keep_reasons()

    def _resume_walk(self) -> None:
        """A walk my reason was kept for goes on after a restart, and I notice where it ends."""
        to = None if self._reasons is None else self._reasons.walking_to
        if to is not None and self._daily is not None and self._daily.walk_to is None:
            self._daily = self._daily.model_copy(update={"walk_to": to})

    def _keep_reasons(self) -> None:
        """Has what changed written to the seat's memory as soon as the home's lock is free: another seat's memory pass
        can hold it, and would take a row written meanwhile back with its own if it failed."""
        if self._work_failed is not None:
            raise self._work_failed
        if self._reasons is not None and self._reasons.unwritten(state=True):
            self._work(self._write_reasons())

    async def _write_reasons(self) -> None:
        held = self._held
        if held is None or self._reasons is None:
            return
        async with held.lock:
            self._reasons.write(held.view, state=True)

    def _work[T](self, job: Coroutine[Any, Any, T]) -> asyncio.Task[T]:
        task = asyncio.create_task(job)
        self._working.add(task)

        def done(ended: asyncio.Task[T]) -> None:
            self._working.discard(ended)
            error = None if ended.cancelled() else ended.exception()
            if error is not None and not isinstance(error, MineWorldError):
                self._work_failed = error  # raised where the seat next keeps something; a lost connection ends it anyway

        task.add_done_callback(done)
        return task

    async def _work_done(self) -> None:
        """Waits a while for the requests and writes still under way, also for a write that an answer begins meanwhile."""
        until = asyncio.get_running_loop().time() + STOP_LEAVE_S
        while self._working and (left := until - asyncio.get_running_loop().time()) > 0:
            await asyncio.wait(self._working, timeout=left)

    async def _send_for(
        self,
        seat: ResumingSeat,
        why: tuple[Sending, ToldReasons] | None,
        request: ActionRequest,
        consult: int | None = None,
    ) -> Answered | RefusedRequest:
        """One request, and its reason (`why`, with `keep_reasons`) kept when the world accepts it. The answer is waited for
        even when the consult is abandoned meanwhile: the world has the request, and what it does is still this person's
        act. `notice_told` needs that as much, or my own act would be news to me. `consult`: the decision it is from, when that is not the one being
        made."""
        number: int | None = self._consult_count + 1 if consult is None else consult

        async def sent() -> Answered | RefusedRequest:
            answer = await seat.submit(request)
            if isinstance(answer, Answered):
                self._considered(seat, request, answer)
                if isinstance(answer.result, Accepted):
                    if request.action_type == daily.WALK_TO:
                        self._daily = daily.armed(self._daily, request)
                        self._walk_end = walk_end.before(
                            self._walk_end, answer.result.accepted.events
                        )
                    if self._reasons is not None and why is not None:
                        events, now = answer.result.accepted.events, self._observation()
                        locale = self._controller.locale
                        self._reasons.accepted(why[0], events, why[1], now, locale, number)
                        self._keep_reasons()
            return answer

        try:
            return await asyncio.shield(self._work(sent()))
        except asyncio.CancelledError:
            number = None
            raise

    def _offer_greetings(self, observation: Observation) -> None:
        """The waiting arrivals the observation lets me talk to; asleep, none: they are forgotten and counted
        (D-LDL-6, interim until G-29)."""
        if observer_asleep(observation):
            self._runner_counts["asleep_dropped"] += self._greetings.drop_waiting()
        self._greetings.offer(observation, self._pending, self._clock())

    def _tellings(self) -> tuple[Telling[Any], ...]:
        return tuple(each for each in (self._received, self._told) if each is not None)

    def _offer_tellings(self, observation: Observation) -> None:
        """What I have got and was told since, last of all: it joins what waits already (`Pending.add`)."""
        store = self._store
        if store is None:
            return
        for telling in self._tellings():
            notice = telling.observed(observation, NameBook.load(store))
            telling.keep(store)
            if notice is not None:
                event = store.cursor() or EventId("0")
                trigger = Trigger(event=event, kind=telling.KIND, speaker=None, words=notice.words)
                self._pending.add(
                    trigger,
                    observation.at,
                    self._clock(),
                    instead_of=notice.instead_of,
                    joins=notice.joins,
                )

    def _offer_feeling(self, observation: Observation) -> None:
        """The `feeling` trigger (S35 N-e, §4.7): when my needs' words change, or on waking. Its event is the newest
        fact the store holds, as `upcoming`'s is; it names no speaker. The baseline moves at each observation, so
        one change is told once."""
        if self._store is None or not self._controller.feeling:
            return
        situation = Situation.of(
            observation,
            NameBook.load(self._store),
            locale=self._controller.locale,
        )
        now = felt_of(situation)
        words = feeling_due(now, self._felt, tell_before=self._controller.feeling_change)
        self._felt = now
        if words is None:
            return
        event = self._store.cursor() or EventId("0")
        trigger = Trigger(event=event, kind="feeling", speaker=None, words=words)
        self._pending.offer(trigger, observation.at, self._clock())

    def _offer_upcoming(self, observation: Observation) -> None:
        """The `upcoming` trigger (§0.4 item 2), when `upcoming_due` says so. Its event is the newest fact the
        store holds, which seeds the request; it names no speaker, so no line supersedes it."""
        if self._store is None:
            return
        situation = Situation.of(
            observation,
            NameBook.load(self._store),
            locale=self._controller.locale,
        )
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
        event = self._store.cursor() or EventId("0")
        trigger = Trigger(event=event, kind="upcoming", speaker=None, words="")
        self._pending.offer(trigger, observation.at, self._clock())

    # ── Scheduled acts (`pr-scheduled-acts.md` §4.3) ──────────────────────────────────────────────

    async def _scheduled(self, seat: ResumingSeat, band: SeatBand) -> None:
        """At each observation, the act due now, submitted under the submit lock; no model is called. An act
        waits for its answer and is never sent twice meanwhile (R2); an unanswered one waits `SCHEDULED_ANSWER_S`,
        a lost one a later connection's observation, and then the board decides (N3)."""
        seen: Seen | None = None
        while True:
            seen = await seat.changed(seen)
            fired = band.next(seen.frame.observation, seen.connection, self._clock())
            if fired is None:
                continue
            index, request = fired
            outcome = await self._send_scheduled(seat, band, index, request, seen)
            if outcome != "not_connected":
                self._lapse_held_act(SOMETHING_ELSE)
            self._log.scheduled(self._scheduled_record(seat, band, index, seen, outcome))

    async def _send_scheduled(
        self, seat: ResumingSeat, band: SeatBand, index: int, request: ActionRequest, seen: Seen
    ) -> str:
        """One scheduled submit and what became of it, for its log record."""
        sent = asyncio.ensure_future(self._submit(seat, request))
        try:
            answer = await before(
                Expiry.after(self._clock(), SCHEDULED_ANSWER_S),
                self._clock,
                lambda: asyncio.shield(sent),
            )
        except (AnswerLost, NotConnected) as lost:
            band.lost(index, seen.connection)
            return "lost" if isinstance(lost, AnswerLost) else "not_connected"
        if isinstance(answer, Expired):
            # The band frees the act on the clock; a late answer still makes it submitted, and is logged.
            record = self._scheduled_record(seat, band, index, seen, "late")
            sent.add_done_callback(lambda done: self._late(band, index, record, done))
            return "timeout"
        band.answered(index, considered=isinstance(answer, Answered))
        return logged_answer(answer)

    def _late(
        self,
        band: SeatBand,
        index: int,
        record: ScheduledRecord,
        done: asyncio.Future[Answered | RefusedRequest | Expired],
    ) -> None:
        """A scheduled submit answered after `SCHEDULED_ANSWER_S`: the world's answer is final, and logged."""
        if done.cancelled() or done.exception() is not None:
            return
        answer = done.result()
        if isinstance(answer, Answered | RefusedRequest):
            band.answered(index, considered=isinstance(answer, Answered))
            self._log.scheduled(record.model_copy(update={"answer": logged_answer(answer)}))

    def _scheduled_record(
        self, seat: ResumingSeat, band: SeatBand, index: int, seen: Seen, outcome: str
    ) -> ScheduledRecord:
        act = band.acts[index]
        return ScheduledRecord(
            seat=str(self._key),
            world_instance=seat.instance,
            act=act.identity(),
            instant=act.instant,
            at=seen.frame.observation.at,
            answer=outcome,
        )

    # ── An act that waits for the end of my own line (`held_act`) ─────────────────────────────────

    async def _do_held_acts(self, seat: ResumingSeat) -> None:
        seen: Seen | None = None
        while True:
            seen = await seat.changed(seen)
            if seen.after(self._newest):
                # As in `_hold`: `_watch` may wake after me, and an act held meanwhile is judged by what I know.
                self._newest = seen
            await self._do_held_act(seat, seen.frame.observation)

    async def _do_held_act(self, seat: ResumingSeat, observation: Observation) -> None:
        """At `observation`, sends the held act, or gives it up, or goes on waiting. No model is asked. It is taken out of
        the memory home before it is sent: a stop between the two costs one act and never does it twice. The home may be
        busy with another seat's memory pass, so the act is judged once more after it, by what I see then."""
        held = self._held_acts.held
        most_s = self._controller.held_act_minutes * 60
        verdict = None if held is None else due(held, observation, most_s)
        if held is None or verdict is None:
            return
        if isinstance(verdict, Lapsed):
            return self._lapse_held_act(verdict.reason)
        async with self._submit_lock:
            if self._held_acts.held is not held:
                return  # What I did while I waited for the lock has ended it.
            self._held_acts.take()
            try:
                await self._write_held_act()
            except asyncio.CancelledError:
                self._hold_again(held)
                raise
            observation = self._observation()
            verdict = due(held, observation, most_s)
            if not isinstance(verdict, ActionRequest):
                why = verdict.reason if isinstance(verdict, Lapsed) else NOT_OPEN
                return self._held_acts.gave_up(held, why, observation.at)
            purpose = None
            if self._reasons is not None:
                why, invented, recalls = held.why, held.invented, held.recalls
                purpose = (Sending(verdict, why, invented, recalls, speech=False), ToldReasons())
            try:
                answer = await self._send_for(seat, purpose, verdict, held.consult)
            except NotConnected:
                return self._hold_again(held)  # nothing was sent
            except AnswerLost:
                return self._held_acts.sent(held, "lost", observation.at)
            except asyncio.CancelledError:
                # I stop, or the seat is handed back, before the world has answered. The log still says what became of it.
                self._held_acts.sent(held, "lost", observation.at)
                raise
        if _accepted(answer):
            self._held_acts.sent(held, logged_answer(answer), observation.at)
            return
        why = TOO_LATE
        if isinstance(answer, Answered):
            why = _read_refusal(self._store_or_raise(), answer)
        self._held_acts.gave_up(held, why, observation.at, logged_answer(answer))

    def _hold_act(self, act: HeldAct) -> None:
        act = act.model_copy(update={"consult": self._consult_count + 1})
        self._held_acts.hold(act, self._observation().at)
        self._keep_held_act()

    def _hold_again(self, act: HeldAct) -> None:
        self._held_acts.held = act
        self._keep_held_act()

    def _lapse_held_act(self, reason: str) -> None:
        if self._held_acts.held is not None:
            self._held_acts.lapse(reason, self._here()[1])
            self._keep_held_act()

    def _keep_held_act(self) -> None:
        self._work(self._write_held_act())

    async def _write_held_act(self) -> None:
        held = self._held
        if held is None:
            return
        async with held.lock:
            self._held_acts.write(held.view)

    def _held_act_over(self, act: HeldAct, at: int, became: str, reason: str | None) -> None:
        self._log.held_act(
            HeldActRecord(
                seat=str(self._key),
                world_instance=self._store_or_raise().identity.world_instance,
                consult=act.consult,
                action_type=act.request.action_type,
                at=at,
                became=became,
                reason=reason,
            )
        )

    async def _line_ends(self, events: tuple[EventId, ...]) -> int | None:
        """When the line ends that my request caused, by my own `spoke` among `events`. The answer to a request and the
        facts it caused come by two ways, so the fact may still have to come."""
        if not events:
            return None
        last = max(map(event_key, events))
        expiry = Expiry.after(self._clock(), SCHEDULED_ANSWER_S)
        while True:
            line, cursor = self._my_line, self._store_or_raise().cursor()
            if line is not None and line[0] in events:
                return line[1]
            if cursor is not None and event_key(cursor) >= last:
                return None
            self._absorbed.clear()
            if isinstance(await before(expiry, self._clock, self._absorbed.wait), Expired):
                return None

    # ── Walking (a `go` choice) ───────────────────────────────────────────────────────────────────

    async def _submit(
        self,
        seat: ResumingSeat,
        request: ActionRequest,
        expiry: Expiry = NEVER,
        send: Callable[[ActionRequest], Awaitable[Answered | RefusedRequest]] | None = None,
    ) -> Answered | RefusedRequest | Expired:
        """One request, one in flight across the consults and the scheduled acts, sent only before `expiry` (§4.4)."""
        answer = await send_locked(
            self._submit_lock, expiry, self._clock, send or seat.submit, request
        )
        if isinstance(answer, Answered) and send is None:  # `_send_for` has done it
            self._considered(seat, request, answer)
        return answer

    def _considered(self, seat: ResumingSeat, request: ActionRequest, answer: Answered) -> None:
        """The world has answered `request`: the observations that show what came of it are the later ones."""
        self._last_action = (seat.connection, answer.action_id)
        cursor = None if self._store is None else self._store.cursor()
        self._moved_on.acted(request, _accepted(answer), cursor)
        if _accepted(answer) and self._held_acts.held is not None:
            self._held_acts.acted(request, self._observation().at)
            self._keep_held_act()
        if self._told is not None and isinstance(answer.result, Accepted):
            # Here, for a request that outlived its thought too: what came of it is my own act, and no news.
            self._told.acted(answer.result.accepted.events)

    def _unanswered(self, line: Trigger, reason: NotAnswered) -> None:
        self._log.unasked(UnaskedRecord(seat=str(self._key), event=line.event, reason=reason))

    def _undecided(self, trigger: Trigger, reason: NotAnswered) -> None:
        """No decision is logged for `trigger`; a person's line gets its row."""
        if trigger.kind == "spoken_to":
            self._unanswered(trigger, reason)

    async def _consults(self, seat: ResumingSeat) -> bool:
        """Runs one consult at a time. Returns `True` when the seat must be handed back (§5.8)."""
        while True:
            for telling in self._tellings():
                telling.give_back()  # what the last turn was to tell, if it never came to an end
            waiting = await self._pending.take()
            trigger, heard_at, received, _ = waiting
            for telling in self._tellings():
                # From here on: an observation that arrives before the consult has begun must not queue the line again.
                telling.consulted(trigger)
            if self._breaker_open() and self._hosted_here(seat):
                # Opened by a decision whose words were refused, which hands nothing back itself (`_handback_due`): it
                # acts now, before the next decision is begun. This trigger is the fallback's, and I do not take it up
                # again after the rejoin; other speakers' lines keep their place, as at any handback.
                self._undecided(trigger, "handed-back")
                return True
            expiry = Expiry.after(received, self._controller.consult_deadline_s)
            observed = await before(expiry, self._clock, self._observed.wait)
            if isinstance(observed, Expired) or expiry.passed(self._clock()):
                self._runner_counts["stale_triggers"] += 1
                self._undecided(trigger, "late")
                continue
            store, spoken = self._store_or_raise(), self._superseded(trigger)
            lost = turn_lost(waiting, store, self._observation(), self._moved_on, spoken)
            if lost is not None:
                self._pending.drop(trigger, lost)
                continue
            consult = self._consult_once(seat, trigger, heard_at, expiry)
            record = await self._pending.unless_preempted(consult, trigger)
            if record is None:
                continue
            if self._handback_due(record) and self._hosted_here(seat):
                return True

    async def _leave_on_stop(self, seat: ResumingSeat) -> None:
        """A shutdown (Ctrl-C, §5.16) gives the seat back at once, within `STOP_LEAVE_S`, and deletes the
        secret. A killed process sends nothing: the hold runs out instead (F-P6-4). A give-back that is not
        confirmed in time keeps the secret and is counted: the next start re-takes the held seat, as after a
        kill (#709)."""
        left: LeaveOutcome = "unconfirmed"
        try:
            async with asyncio.timeout(STOP_LEAVE_S):
                left = await seat.leave()
        except Exception:
            left = "unconfirmed"
        self._give_back(left)

    # ── One consult ───────────────────────────────────────────────────────────────────────────────

    async def _consult_once(
        self, seat: ResumingSeat, trigger: Trigger, heard_at: int, expiry: Expiry
    ) -> ConsultRecord:
        """One consult on `trigger`, whose fact is at world time `heard_at`, within the trigger's `expiry`.

        Recall is made at the later of the newest observation's `at` and `heard_at`. The observation can trail
        the facts already absorbed by a frame (D-P6b-30); at 12x a 100 ms tick is 1.2 world seconds, and recall
        at `observation.at` alone drops the trigger line and every line said in the same lag, since L0 keeps
        only records at or before the query's `at` (D-P6-41).
        """
        told = None
        if self._reasons is not None:
            told = self._reasons.told(NameBook.load(self._store_or_raise()))
        self._unmet = (*self._unmet, *self._held_acts.told())
        prepared = prepare(
            seat=self._key,
            store=self._store_or_raise(),
            stack=self._stack,
            controller=self._controller,
            fill_config=self._fill,
            said_from=self._said_from,
            observation=self._observation(),
            trigger=trigger,
            heard_at=heard_at,
            holding=True,
            unmet=self._unmet,
            reasons=told,
        )
        self._reach.consulted(trigger)
        self._reach.left(line.trigger for line in self._pending.held())
        world_at = prepared.world_at
        # QS28c-3: a withheld scope is logged before the consult's record, and no model sees its lines.
        for defect in prepared.defects:
            self._runner_counts["scope_defects"] += 1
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
        held_s = 0.0
        send: Callable[[ActionRequest], Awaitable[Answered | RefusedRequest]] | None = None
        if self._told is not None:
            send = partial(self._send_for, seat, None)

        def read() -> None:
            """A model has answered this prompt. Said at once: newer words can abandon the consult while a line is held or
            the world considers a request."""
            if self._reasons is not None and told is not None:
                self._reasons.ended(told, answered=True)
                self._keep_reasons()

        def sending(this: Sending) -> None:
            nonlocal send
            assert told is not None, "a consult without reasons says of none"
            read()
            send = partial(self._send_for, seat, (this, told))

        async def hold(proposal: Proposal) -> float | None:
            nonlocal held_s
            read()
            spent = await self._hold(seat, proposal, trigger)
            held_s += spent or 0.0
            return spent

        async def submit(request: ActionRequest) -> Answered | RefusedRequest | Expired:
            # The wall time a line was held does not spend the trigger's deadline (CC-d §4.4; `consult`).
            answer = await self._submit(seat, request, Expiry(expiry.at + held_s), send)
            return answer if isinstance(answer, Expired) else answered(request, answer)

        async def settle(request: ActionRequest) -> Answered | RefusedRequest:
            answer = await self._submit(seat, request, send=send)
            assert not isinstance(answer, Expired), "a submit without a deadline does not expire"
            return answered(request, answer)

        def answered(
            request: ActionRequest, answer: Answered | RefusedRequest
        ) -> Answered | RefusedRequest:
            answers.append(_answer_kind(answer))
            if isinstance(answer, Answered) and isinstance(answer.result, Accepted):
                said.extend(answer.result.accepted.events)
                if request.action_type == daily.WALK_TO:
                    # An accepted `go` arms `reached`; the world walks it (`ARC-391`, D-LDL-7).
                    self._daily = daily.armed(self._daily, request)
                    self._walk_end = walk_end.before(self._walk_end, answer.result.accepted.events)
            return answer

        # MA-3a: every model call of this consult is made for one world instant, the instant its recall is made
        # at (`world_at` above), from the newest observation and the trigger's fact; the world-day ceilings read it.
        async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
            return await self._gateway.complete(
                self._key,
                request,
                timeout_s=timeout,
                world_at=world_at,
                world_instance=seat.instance,
            )

        deps = ConsultDeps(
            ask=ask,
            newest=self._newest_state,
            current=lambda: not self._superseded(trigger),
            submit=submit,
            clock=self._clock,
            sleep=self._sleep,
            policies=self._policies,
            limits=ConsultLimits(expiry=expiry, max_calls=self._controller.max_calls),
            affordable=lambda request: self._gateway.affords(
                self._key, request, world_at=world_at, world_instance=seat.instance
            ),
            refusal=lambda answer: _read_refusal(self._store_or_raise(), answer),
            hold=hold,
            must_wait=lambda proposal: (
                hold_until(proposal, trigger, self._observation()) is not None
            ),
            settle=settle,
            line_ends=self._line_ends,
            hold_act=self._hold_act,
            begun=self._pending.settling,
            sending=sending,
        )
        record = await decide(prepared.consult, deps)
        self._unmet = unmet_after(self._unmet, record)
        for telling in self._tellings():
            telling.ended(was_answered(record))
            telling.keep(self._store_or_raise())
        if self._reasons is not None and told is not None:
            self._reasons.ended(told, answered=was_answered(record))
            self._keep_reasons()
        self._daily = daily.consulted(self._daily, self._observation().at)
        if record.outcome == "stale":
            # The deadline passed before any request reached the model (#821, operator 2026-12-12): like a trigger
            # found stale before its consult, it is counted, not logged, and does not hand the seat back, unless it is
            # the `STALE_STREAK`-th in a row, which is logged as a handback (cause `stale-streak`).
            self._runner_counts["stale_triggers"] += 1
            self._stale_streak += 1
            if self._stale_streak < STALE_STREAK:
                self._undecided(trigger, "late")
                return record
            record = stale_streak_record(record)
        self._stale_streak = 0
        self._account(seat, prepared.decision, record, tuple(answers), tuple(said))
        return record

    async def _hold(self, seat: ResumingSeat, proposal: Proposal, trigger: Trigger) -> float | None:
        """CC-d §4.4: a decided line to someone who holds the floor, or while I do, waits for an observation whose
        `at` reaches the line's end (`hold.hold_until`): observation time, never wall time, whatever the time scale
        (M-5). Returns the wall seconds held, or `None` when the line went stale meanwhile (#821): the conversation
        ended, or I set out or fell asleep (`hold.stale`). A newer line of the same speaker cancels the consult and
        its hold (`Pending.unless_preempted`)."""
        seen = self._newest
        partner = line_to(proposal)
        if seen is None or partner is None:
            return 0.0
        until = hold_until(proposal, trigger, seen.frame.observation)
        if until is None:
            return 0.0
        self._runner_counts["held_replies"] += 1
        store = self._store_or_raise()
        since = reference(trigger, partner, store.cursor())
        started = self._clock()
        while True:
            observation = seen.frame.observation
            if stale(since, partner, store, observation, self._moved_on) is not None:
                self._runner_counts["dropped_held"] += 1
                return None
            if released(until, observation) or (
                self._controller.words_with_act and self._superseded(trigger)
            ):
                # Superseded, a consult that has decided an act is not abandoned; its words are dropped before they
                # are sent (`parts`).
                return self._clock() - started
            seen = await seat.changed(seen)
            if seen.after(self._newest):
                # `_watch` waits for the same observation and may wake after me. The request is built from the newest
                # one I know (`_newest_state`): built from the one before, it would still find the line in flight.
                # `_watch` skips nothing: it asks for what comes after the last one it handled itself. That holds
                # because its body awaits nothing between setting `_newest` and asking again.
                self._newest = seen

    def _observation(self) -> Observation:
        if self._newest is None:
            raise RuntimeError("a consult runs only after an observation has arrived")
        return self._newest.frame.observation

    def _here(self) -> tuple[PlaceId | None, int]:
        if self._newest is None:
            return None, 0
        observation = self._newest.frame.observation
        location = observation.self_location
        return (None if location is None else location.place), observation.at

    def _newest_state(self) -> NewestState:
        observation = self._observation()
        return NewestState(
            situation=Situation.of(
                observation,
                NameBook.load(self._store_or_raise()),
                locale=self._controller.locale,
                holding=True,
                elsewhere_only=self._controller.open_choice,
            ),
            observation=observation,
        )

    def _store_or_raise(self) -> SeatView:
        if self._store is None:
            raise RuntimeError("the store is opened before the seat serves")
        return self._store

    def _superseded(self, trigger: Trigger) -> bool:
        """A newer line from the trigger's speaker arrived after the trigger (§5.3, pre-submit check)."""
        if trigger.speaker is None:
            return False
        last = self._last_line.get(trigger.speaker)
        return last is not None and event_key(last) > event_key(trigger.event)

    def _account(
        self,
        seat: ResumingSeat,
        inputs: DecisionInput,
        record: ConsultRecord,
        answers: tuple[str, ...],
        said: tuple[EventId, ...] = (),
    ) -> None:
        self._consult_count += 1
        decision = DecisionRecord(
            seat=str(self._key),
            consult=self._consult_count,
            input=inputs,
            record=record,
            answers=answers,
            said=said,
            world_instance=seat.instance,
        )
        self._log.append(decision)
        self._said_from.add(decision)
        self._records.append(decision)
        outcome = breaker_outcome(record)
        if outcome is not None:
            now = self._clock()
            before = self._breaker.state(now).kind
            state = self._breaker.observe(outcome, now, seat.welcome.world.time_scale)
            if state.kind == "open" and before != "open":
                self._runner_counts["breaker_trips"] += 1
        if self._consult_count % 50 == 0:
            self._log.counters(self._counters())

    def _handback_due(self, record: ConsultRecord) -> bool:
        """The fallback is not asked for a decision whose words were refused (`pr-spoken-claims.md` §3.1), not even when
        the failed call after it opens the breaker."""
        if record.outcome in FALLBACK_OUTCOMES:
            return True
        return record.cause not in UNSAID and self._breaker_open()

    def _breaker_open(self) -> bool:
        return self._breaker.state(self._clock()).kind == "open"

    # ── Ending ────────────────────────────────────────────────────────────────────────────────────

    def _counters(self) -> Counters:
        return counters_from(self._records).model_copy(
            update=self._runner_counts
            | {"reply_out_of_reach": self._reach.count}
            | {"never_offered": self._moved_on.never_offered}
            | {"told": {} if self._told is None else self._told.counters()}
            | self._pending.counts()
            | self._guard.counts()
        )

    def _close(self) -> None:
        # A seat refused before its store was opened (D-P6b-21) has no directory to write its counters into.
        if self._store_dir.is_dir():
            self._log.counters(self._counters())
        if self._held is not None:
            # The home is the process's: released here, closed by `SeatHomes` with its last seat.
            self._homes.release(self._key)
            self._held = None
            self._store = None
            self._cursor.store = None


def layer_policies(config: CognitionConfig, seat: str, backend: str) -> LayerPolicies:
    """The seat's three retry layers, bound from the configuration (the hosted and the lockstep seat alike)."""
    retry = RetryRegistry.installed()
    return LayerPolicies(
        transport=_bind(retry, config, seat, backend, "transport"),
        content=_bind(retry, config, seat, backend, "content"),
        semantic=_bind(retry, config, seat, backend, "semantic"),
    )


def _bind(
    registry: RetryRegistry, config: CognitionConfig, seat: str, backend: str, layer: Layer
) -> BoundRetry:
    chosen = layer_policy(config, seat, backend, layer)
    return registry.bind(chosen.policy, dict(chosen.parameters), f"retry.{layer}")


def _accepted(answer: Answered | RefusedRequest) -> bool:
    return isinstance(answer, Answered) and isinstance(answer.result, Accepted)


def _read_refusal(store: SeatView, answer: Answered) -> str:
    """The re-ask's refusal note, a refusal wording read with this seat's names (FR-1 §4.6)."""
    return refusal_note(answer, lambda wording: worded.read(wording, NameBook.load(store)).text)


def _answer_kind(answer: Answered | RefusedRequest) -> str:
    """What the world said to one submit, as the decision log writes it (`DecisionRecord.answers`)."""
    if isinstance(answer, RefusedRequest):
        return f"refused:{answer.code}"
    if isinstance(answer.result, Accepted):
        return "accepted"
    return "unavailable" if answer.result == "unavailable" else "rejected"

"""Trigger detection and what waits while one consult is in flight (pr-s10-p6 §5.4, C11).

T1 (spoken to): a `spoke` fact whose listener is me and whose speaker is not me. T3 (a remembered person entered my
place): an `arrived` or `person-entered-place` fact for a person with a stable L3 fact, in the place I am in, at
most once per counterpart per cooldown. `detect` reads a batch the store has already absorbed (R-P6-FG-1, I-P6-6);
it reads no clock, the caller passes the world time. `Pending` holds one consult in flight and what waits for the
next: each speaker's newest line to me, in the order heard, or one trigger of another kind, of which the newer
replaces the older (the seat is dirty; step-17 §3.4.5).

Two kinds come from `pr-le-leave-early.md` (LE-c). `complaint` (§0.5): a `late-for-shift` fact in which I am the
employee or the manager, rendered as one line in my words. `upcoming` (§0.4 item 2): not a fact but the time; the
runner asks `upcoming_due` at each observation, once when a punctual next part is within `horizon_minutes`, then
every `reask_minutes` until I set out, arrive, or the part begins. Neither decides anything: the model does.

`Guard` (pr-conversation-closings D-CC-9 G4, G5, D-CC-10) decides only whether a line spoken to me is worth a
consult, never what the world allows: a line from someone the world has parted me from (`closed`), a repeated line
once the conversation has had room for a closing section (`repeat`), or a line past the conversation's consult budget
(`budget`) is absorbed into memory and not consulted. Each is counted per seat, by reason.
"""

from __future__ import annotations

import asyncio
from collections.abc import Callable, Coroutine, Mapping, Sequence
from dataclasses import dataclass
from typing import Any, Literal, NamedTuple

from mineworld_sdk.wire.contract import Observation, PerceivedEvent, PlaceId, SystemRejection
from mineworld_sdk.wire.ids import EntityId, EntityIdField, JsonValue

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.prompt import DAILY_KINDS, WORDED_KINDS, Trigger
from mineworld_cognition.controller.repeats import exchange, repeated
from mineworld_cognition.controller.situation import NextPart, Situation
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.names import SOMEONE, NameBook

SPOKE = "spoke"
LATE_FOR_SHIFT = "late-for-shift"
ORDINALS = ("first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth")
ARRIVAL_EVENTS = frozenset({"arrived", "person-entered-place"})


def detect(
    facts: Sequence[PerceivedEvent],
    me: EntityId,
    store: SeatView,
    here: PlaceId | None,
    now_at: int,
    greeted: dict[EntityId, int],
    greet_cooldown_s: int,
    due_events: Mapping[str, str] | None = None,
) -> list[Trigger]:
    """The triggers of one absorbed batch, in fact order. `greeted` maps a person to the world second of their
    last T3 trigger; the caller records the triggers it gets back. `due_events` are the fact types the fillers
    listed for the seat name, each with its line (S31-d §5.8.4): such a fact is a `due` trigger. Empty or absent,
    as for a seat no filler lists, no `due` trigger is raised."""
    known = _stable_people(store)
    triggers: list[Trigger] = []
    due = due_events or {}
    for fact in facts:
        body = body_of(fact)
        if fact.event_type in due:
            triggers.append(
                Trigger(event=fact.id, kind="due", speaker=None, words=due[fact.event_type])
            )
        elif fact.event_type == SPOKE:
            listener = person_of(body, "listener")
            speaker = person_of(body, "speaker")
            if listener == me and speaker is not None and speaker != me:
                words = body.get("utterance")
                triggers.append(
                    Trigger(
                        event=fact.id,
                        kind="spoken_to",
                        speaker=speaker,
                        words=words if isinstance(words, str) else "",
                        until=line_until(body),
                    )
                )
        elif fact.event_type in ARRIVAL_EVENTS and here is not None and fact.place == here:
            person = person_of(body, "person")
            if person is None or person == me or person not in known:
                continue
            last = greeted.get(person)
            if last is not None and now_at - last < greet_cooldown_s:
                continue
            triggers.append(Trigger(event=fact.id, kind="arrived", speaker=person, words=""))
        elif fact.event_type == LATE_FOR_SHIFT:
            line = complaint_line(body, me, NameBook.load(store))
            if line is not None:
                triggers.append(Trigger(event=fact.id, kind="complaint", speaker=None, words=line))
    return triggers


def complaint_line(body: dict[str, JsonValue], me: EntityId, names: NameBook) -> str | None:
    """employment's `late-for-shift` (§0.6) in my words, when I am its employee or its manager; else `None`.

    *"Alice was 12 minutes late for the shift at the Café — the third time."* Every part the fact
    does not carry is left out; nothing is inferred."""
    employee, manager = person_of(body, "employee"), person_of(body, "manager")
    if employee is None or me not in (employee, manager):
        return None
    mine = me == employee
    who = "I" if mine else names.person(employee)
    employer = person_of(body, "employer")
    named = None if employer is None else names.person(employer)
    shift = ("my shift" if mine else "the shift") + (
        "" if named is None or named == SOMEONE else f" at {named}"
    )
    late_by, count = _int(body.get("late_by")), _int(body.get("count"))
    if body.get("absent") is True:
        line = f"{who} did not come to {shift}"
    elif late_by is not None:
        line = f"{who} was {-(-late_by // 60)} minutes late for {shift}"
    else:
        line = f"{who} was late for {shift}"
    if count is not None and count >= 1:
        nth = ORDINALS[count - 1] if count <= len(ORDINALS) else f"{count}th"
        line += f" — the {nth} time"
    level = body.get("level")
    tail = {"warning": " It is a warning.", "final": " It is a final warning."}
    return line + "." + (tail.get(level, "") if isinstance(level, str) else "")


@dataclass(frozen=True, slots=True)
class Asked:
    """The last `upcoming` ask: about the part beginning at `from_at`, at world second `at`."""

    from_at: int
    at: int


class Felt(NamedTuple):
    """How I feel at one observation (S35 N-e): my need words in the pack's order, and whether I sleep."""

    pairs: tuple[tuple[str, str], ...]
    asleep: bool


def felt_of(situation: Situation) -> Felt:
    """What `needs` and `asleep` disclose to me now, as the situation holds it."""
    pairs = tuple((feeling.need, feeling.word) for feeling in situation.feelings)
    return Felt(pairs=pairs, asleep=situation.asleep_since is not None)


def feeling_due(now: Felt, last: Felt | None, *, tell_before: bool = False) -> str | None:
    """The line a `feeling` trigger carries, or `None` (S35 N-e, `pr-s35-ne-presentation.md` §4.7). Pure.

    The first observation only sets the baseline. While I sleep nothing is asked. On waking I am told so once.
    Otherwise I am told each need word that changed since the previous observation, and nothing else.
    `tell_before` (`[controller] feeling_change`, `pr-fn-felt-needs.md` D-FN-5) adds the word of the previous
    observation, so that a feeling that eases does not read like one that grows. A feeling that was not
    disclosed then has no word before."""
    if last is None or now.asleep:
        return None
    if last.asleep:
        return "I notice that I am awake again."
    before = dict(last.pairs) if tell_before else {}
    changed = [
        f"{need}: {word} (before: {before[need]})" if need in before else f"{need}: {word}"
        for need, word in now.pairs
        if (need, word) not in last.pairs
    ]
    if not changed:
        return None
    return "I notice how I feel: " + "; ".join(changed) + "."


def upcoming_due(
    next_part: NextPart | None,
    here: EntityId | None,
    walking: bool,
    now_at: int,
    horizon_s: int,
    reask_s: int,
    last: Asked | None,
) -> bool:
    """Whether to ask the seat about its punctual next part now (§0.4 item 2). Pure."""
    if next_part is None or not next_part.punctual or walking or here == next_part.place:
        return False
    if not next_part.from_at - horizon_s <= now_at < next_part.from_at:
        return False
    return last is None or last.from_at != next_part.from_at or now_at - last.at >= reask_s


def _int(value: JsonValue) -> int | None:
    return value if isinstance(value, int) and not isinstance(value, bool) else None


def line_until(body: dict[str, JsonValue]) -> int | None:
    """The world second a `spoke` line ends: its `until` (schema 2, CC-d §4.2). A schema-1 `spoke` has none, and its
    line is read as ending where it began (`None`: nothing to hold). Only old cassettes and the suite's own
    fixtures still carry schema 1; every world since CC-d states `until` (ARC-393)."""
    return _int(body.get("until"))


def body_of(fact: PerceivedEvent) -> dict[str, JsonValue]:
    """The owning pack's payload object of a fact; an empty object when the payload is not one."""
    body = fact.payload.payload
    return body if isinstance(body, dict) else {}


def person_of(body: dict[str, JsonValue], key: str) -> EntityId | None:
    """A person reference of a payload: `{"entity": "<id>", ...}`, or `None` when absent or malformed."""
    reference = body.get(key)
    if not isinstance(reference, dict):
        return None
    entity = reference.get("entity")
    return EntityId(entity) if isinstance(entity, str) else None


def _stable_people(store: SeatView) -> set[EntityId]:
    rows = store.connection.execute(
        "SELECT entity FROM stable WHERE seat = ?", (store.seat_id,)
    ).fetchall()
    return {EntityId(row[0]) for row in rows}


class Waiting(NamedTuple):
    """A trigger that waits, with the world time of the fact it was detected on (`heard_at`) and the runner's clock
    when it was offered (`received_at`)."""

    trigger: Trigger
    heard_at: int
    received_at: float
    waited: bool = False
    """A person's line heard while the seat was busy with something else: another person's line waited before it, or a
    consult ran. When its turn comes the world may have moved on, so it is checked first (`hold.turn_lost`)."""


type Unasked = Literal["full", "ended", "moved-on", "superseded"]
"""Why a person's line lost its turn: too many people were waiting; the conversation ended (which is also how the
world ends it when the speaker leaves for good); I set out or fell asleep; its speaker has said something since that
does not wait here, so the answer would be dropped before it was sent."""
UNASKED: tuple[Unasked, ...] = ("full", "ended", "moved-on", "superseded")

type NotAnswered = Literal[
    "full",
    "ended",
    "moved-on",
    "superseded",
    "newer",
    "closed",
    "repeat",
    "budget",
    "late",
    "preempted",
    "handed-back",
]
"""Every way a person's line to me ends without a decision of its own: `Unasked`; its speaker said something `newer`
before its turn; a `suppression` (`closed`, `repeat`, `budget`); its reply deadline had passed before it was asked about
(`late`, hosted); its consult was abandoned for the speaker's newer words (`preempted`, hosted); or the seat was given
to the fallback before it was asked about (`handed-back`, hosted)."""

type Unanswered = Callable[[Trigger, NotAnswered], None]
"""Told of each such line, once: the seat's decision log writes a row (`log.UnaskedRecord`)."""


def _untold(_line: Trigger, _reason: NotAnswered) -> None:
    pass


class Pending:
    """What waits while a consult runs: people's lines to me, one per speaker, or one trigger of another kind.
    `take` waits for the first and removes it.

    **Lines** (`spoken_to`) wait in the order their speakers were heard, at most `speakers_waiting` of them. A newer
    line of the same speaker supersedes the older one and keeps its turn (a burst is answered at its newest line,
    §4.5; keeping the turn means two people who talk on cannot push each other back for ever). Another speaker's
    line never displaces one (red-team P-1): it waits behind it. Waiting is about being asked: whoever is asked may
    still say nothing.

    **Another kind** of trigger never displaces a person's words (PR-B red-team #565: an `arrived` once overwrote a
    player's unanswered line) and does not wait behind them: it is dropped. A line displaces it. Among themselves
    the newer replaces the older, except that a waiting `upcoming` (the commute to a Commitment, red team #825 C3)
    or `feeling` (a body signal, pr-lm-daily-life r3) is not displaced by a trigger of `controller.daily`
    (`reached`, `agenda`, `rhythm`). Every trigger lost by these rules is counted in `superseded`; a line that lost
    its turn is counted in `unasked`, by reason."""

    def __init__(self, speakers_waiting: int = 4, unanswered: Unanswered = _untold) -> None:
        self._unanswered = unanswered
        self._speakers_waiting = speakers_waiting
        """`[controller] speakers_waiting`. At 1, whoever speaks second is never asked about."""
        self._waiting: list[Waiting] = []
        """Lines of distinct speakers, or a single trigger of another kind; never both."""
        self._consulting = False
        self._settling = False
        """The consult has decided an act (`settling`), so it is no longer abandoned."""
        self._ready = asyncio.Event()
        self._changed = asyncio.Event()
        """Set by every `offer` that changes what waits; `unless_preempted` waits on it."""
        self.superseded = 0
        """Triggers displaced by a newer one, or of another kind dropped behind a person's words."""
        self.unasked: dict[Unasked, int] = dict.fromkeys(UNASKED, 0)
        """People's lines that lost their turn, by reason."""
        self.preempted = 0
        """Consults abandoned because a person's newer words superseded their trigger (`unless_preempted`)."""

    def offer(self, trigger: Trigger, heard_at: int, received_at: float) -> None:
        if trigger.kind == "spoken_to":
            self._offer_line(trigger, heard_at, received_at)
            return
        if self._waiting:
            self.superseded += 1
            kept = self._waiting[0].trigger.kind
            if kept == "spoken_to" or (
                kept in ("upcoming", "feeling") and trigger.kind in DAILY_KINDS
            ):
                return
        self._set([Waiting(trigger, heard_at, received_at)])

    def add(
        self,
        trigger: Trigger,
        heard_at: int,
        received_at: float,
        instead_of: str,
        *,
        joins: bool = False,
    ) -> None:
        """What I notice beside anything else (`received`): it displaces nothing. When nothing waits it waits, unless it
        only `joins`. When a trigger that is told in words waits, its lines join that one, in place of `instead_of`, what
        it said before. Behind a person's words, or a kind that has no line of its own, it is not taken: the caller offers
        it again. Without words it only takes back `instead_of`."""
        if not self._waiting:
            if trigger.words and not joins:
                self._set([Waiting(trigger, heard_at, received_at)])
            return
        first = self._waiting[0]
        if first.trigger.kind not in WORDED_KINDS:
            return
        gone = instead_of.split("\n")
        lines = [line for line in first.trigger.words.split("\n") if line not in gone]
        if trigger.words:
            lines.append(trigger.words)
        if not lines:
            self.take_waiting()
            return
        joined = first.trigger.model_copy(update={"words": "\n".join(lines)})
        self._waiting[0] = first._replace(trigger=joined)

    def reworded(self, line: str, now: str) -> None:
        """Says `now` in place of `line` in what waits, and changes nothing where `line` is not said."""
        for turn, waiting in enumerate(self._waiting):
            lines = waiting.trigger.words.split("\n")
            if waiting.trigger.kind in WORDED_KINDS and line in lines:
                words = "\n".join(now if each == line else each for each in lines)
                self._waiting[turn] = waiting._replace(
                    trigger=waiting.trigger.model_copy(update={"words": words})
                )

    def _offer_line(self, trigger: Trigger, heard_at: int, received_at: float) -> None:
        lines = [waiting for waiting in self._waiting if waiting.trigger.kind == "spoken_to"]
        self.superseded += len(self._waiting) - len(lines)
        line = Waiting(trigger, heard_at, received_at, waited=bool(lines) or self._consulting)
        for turn, older in enumerate(lines):
            if older.trigger.speaker == trigger.speaker:
                self.superseded += 1
                self._unanswered(older.trigger, "newer")
                lines[turn] = line._replace(waited=older.waited)
                break
        else:
            if len(lines) >= self._speakers_waiting:
                self.drop(trigger, "full")
                return
            lines.append(line)
        self._set(lines)

    def drop(self, line: Trigger, why: Unasked) -> None:
        """A person's line that lost its turn: counted, and told."""
        self.unasked[why] += 1
        self._unanswered(line, why)

    def _set(self, waiting: list[Waiting]) -> None:
        self._waiting = waiting
        self._ready.set()
        self._changed.set()

    async def take(self) -> Waiting:
        while True:
            await self._ready.wait()
            waiting = self.take_waiting()
            if waiting is not None:
                return waiting

    async def unless_preempted[T](
        self, consult: Coroutine[Any, Any, T], current: Trigger
    ) -> T | None:
        """Runs the consult on `current`, abandoning it (cancelled, `None`) as soon as a person's newer words wait and
        would supersede it: `current` is not someone's words, or is older words of the same speaker. The
        player's line then gets the model next instead of queueing behind an answer that would be dropped (red team
        #565, gate 2), after any line heard before it. Another speaker's line waits its turn. A started model call is
        charged on cancellation (C1).

        Cancelled itself (a stop, D-P6-43), it cancels and awaits the consult before re-raising, so no consult outlives
        its seat (red team, gate 3: an orphan ran on after the stop and its started call went uncharged).

        Either way the consult is cancelled until it has ended ([`cancel_until_done`]), not once (#703)."""
        task = asyncio.ensure_future(consult)
        changed: asyncio.Future[Any] | None = None
        self._consulting, self._settling = True, False
        try:
            while True:
                if not self._settling and self._preempts(current):
                    self.preempted += 1
                    if current.kind == "spoken_to":
                        self._unanswered(current, "preempted")
                    await cancel_until_done(task)
                    return None
                self._changed.clear()
                changed = asyncio.ensure_future(self._changed.wait())
                await asyncio.wait({task, changed}, return_when=asyncio.FIRST_COMPLETED)
                if task.done():
                    return task.result()
        except asyncio.CancelledError:
            await cancel_until_done(task)
            raise
        finally:
            self._consulting = False
            if changed is not None:
                changed.cancel()

    def settling(self) -> None:
        """The running consult has decided an act: it goes on to the end whatever is said meanwhile, since what was
        done is done, and drops only its words (`parts`, `ARC-402`)."""
        self._settling = True

    def peek(self) -> Waiting | None:
        """The next waiting trigger, left where it is."""
        return self._waiting[0] if self._waiting else None

    def held(self) -> tuple[Waiting, ...]:
        """Everything that waits, in order: what a lockstep seat saves between steps."""
        return tuple(self._waiting)

    def wait_on(self) -> None:
        """No turn is given now: the lines that wait are judged when theirs comes (`Waiting.waited`)."""
        self._waiting = [
            each._replace(waited=True) if each.trigger.kind == "spoken_to" else each
            for each in self._waiting
        ]

    def restore(self, waiting: Sequence[Waiting]) -> None:
        """What `held` said, in a new process."""
        self._set(list(waiting))

    def take_waiting(self) -> Waiting | None:
        """The next waiting trigger, removed, or `None`, without waiting: lockstep's one-thread step (`lockstep.py`)."""
        waiting = self._waiting.pop(0) if self._waiting else None
        if not self._waiting:
            self._ready.clear()
        return waiting

    def counts(self) -> dict[str, int]:
        """The counters of what waited, as the decision log names them."""
        unasked = {f"unasked_{why.replace('-', '_')}": n for why, n in self.unasked.items()}
        return {
            "superseded_triggers": self.superseded,
            "preempted_consults": self.preempted,
        } | unasked

    def _preempts(self, current: Trigger) -> bool:
        return any(
            waiting.trigger.kind == "spoken_to"
            and (current.kind != "spoken_to" or current.speaker == waiting.trigger.speaker)
            for waiting in self._waiting
        )


CLOSED = "conversation-closed"
"""conversation's refusal of `talk` between a parted pair (D-CC-6)."""
CLOSING_SECTION = 4
"""K of G5 (b): the lines a conversation must already hold before a repeated line is suppressed. The minimal closing
section, a pre-closing pair plus a terminal pair (Schegloff & Sacks 1973, pp. 303-304; design §2)."""
SUPPRESSIONS = ("closed", "repeat", "budget")


class Guard:
    """Whether a trigger is worth a consult (G4, G5, D-CC-10), counting each one it suppresses by reason.

    Only a `spoken_to` trigger is ever suppressed, and every condition is read from the newest observation (G4) or the
    seat's memory store (G5, the budget), never from process memory, so a resumed seat decides the same way
    (`ARC-383`). `consult_s` is `[controller] consult_minutes` in world seconds; 0, the default, is no budget."""

    def __init__(self, consult_s: int = 0, unanswered: Unanswered = _untold) -> None:
        self._unanswered = unanswered
        self.consult_s = consult_s
        self.suppressed = dict.fromkeys(SUPPRESSIONS, 0)

    def admits(self, trigger: Trigger, store: SeatView, observation: Observation | None) -> bool:
        reason = suppression(trigger, store, observation, self.consult_s)
        if reason is None:
            return True
        self.suppressed[reason] += 1
        self._unanswered(trigger, reason)
        return False

    def counts(self) -> dict[str, int]:
        """The guard's counters, as the decision log names them."""
        return {f"suppressed_{reason}": count for reason, count in self.suppressed.items()}


def suppression(
    trigger: Trigger, store: SeatView, observation: Observation | None, consult_s: int
) -> Literal["closed", "repeat", "budget"] | None:
    """Why `trigger` gets no consult, or `None`. In order:

    - `closed` (G4): the observation shows my `talk` to the speaker refused `conversation-closed`. Out of reach alone
      never suppresses: I may decide to walk over.
    - `repeat` (G5): the line, in the guard's normal form (digits kept), repeats one of the speaker's last 3 lines to
      me, and the conversation already held `CLOSING_SECTION` lines before it.
    - `budget` (D-CC-10): the line came `consult_s` or more world seconds after the conversation started."""
    speaker = trigger.speaker
    if trigger.kind != "spoken_to" or speaker is None:
        return None
    if observation is not None and parted(observation, speaker):
        return "closed"
    held = exchange(store, speaker, trigger.event)
    if held.lines - 1 >= CLOSING_SECTION and repeated(held):
        return "repeat"
    if consult_s > 0 and held.since is not None and held.at - held.since >= consult_s:
        return "budget"
    return None


def parted(observation: Observation, speaker: EntityId) -> bool:
    """Whether the observation shows my `talk` to `speaker` refused `conversation-closed`: the world parted us (G4)."""
    for offer in observation.affordances:
        reason = offer.unavailable_reason
        if (
            offer.action_type == "talk"
            and offer.target == speaker
            and isinstance(reason, SystemRejection)
            and reason.system.code == CLOSED
        ):
            return True
    return False


class GreetingsState(CognitionModel):
    """`Greetings` as data: who was greeted when, the arrivals waiting, and who the last observation let me talk to."""

    greeted: dict[EntityIdField, int]
    waiting: list[tuple[Trigger, int]]
    reach: list[EntityIdField]
    reach_at: int | None


RECANCEL_AFTER_S = 0.5
"""How long a cancelled consult is given to end before it is cancelled again (#703). Ending normally takes
milliseconds (the HTTP stack closes its connection); the wait leaves that cleanup alone and only re-delivers a
cancellation that was lost."""


async def cancel_until_done(task: asyncio.Future[Any]) -> None:
    """Cancels `task` and waits for it to end, cancelling it again every `RECANCEL_AFTER_S` while it runs on.

    One `cancel()` is not always delivered (#703). Seen on CPython 3.13 with anyio 4.15: a cancellation that lands
    while httpcore2 is still in `connect_tcp` is absorbed. The model request is then sent anyway, and the consult
    waits for its answer until its own deadline (`consult_deadline_s`, 20 s). Meanwhile the person's words it was
    cancelled for wait in the slot, and they are dropped as stale when the consult finally ends. Cancelling again
    ends it within one interval. The task's outcome is retrieved here; the caller does not use it."""
    while not task.done():
        task.cancel()
        await asyncio.wait({task}, timeout=RECANCEL_AFTER_S)
    await asyncio.gather(task, return_exceptions=True)


GREETING_WAIT_S = 900
"""How long, in world seconds, an arrival waits for the person to come within talking range (15 world minutes)."""


class Greetings:
    """When an `arrived` trigger becomes a consult (DM-20261128-4 A4; operator, 2026-11-27: "跳过没人听见的打招呼",
    skip the greeting nobody can hear). An arrival waits here until the world offers me `talk` to that person — the
    server decides who is within talking range — and only then is it offered to the pending slot and marked greeted
    (`greeted`, the T3 cooldown `detect` reads). An arrival nobody can hear costs no consult, and it is not marked:
    the person is greeted when they come within range (red-team #565). A newer arrival of the same person replaces
    the waiting one, and an arrival that waited `GREETING_WAIT_S` world seconds expires unmarked (red team, gate 2):
    a greeting is for coming in, not for whenever someone later walks past."""

    def __init__(self) -> None:
        self.greeted: dict[EntityId, int] = {}
        self._waiting: dict[EntityId, tuple[Trigger, int]] = {}
        self._reach: set[EntityId] = set()
        """Who the last observation let me talk to (§11.17), as of `_reach_at`."""
        self._reach_at: int | None = None
        """The world second of that observation: only an observation from **before** an arrival proves the person
        was already in reach (red team 565-g7 hole A: the observation of a real arrival can be handled before its
        `arrived` fact)."""

    def arrived(self, trigger: Trigger, at: int) -> None:
        """Holds the arrival until the person is in reach, unless an observation from before the arrival already
        had them in reach: presence discloses every position change as `arrived`, and a person already within
        talking range who shifts, sits or is nudged has not come in (§11.17; the sixth gate greeted Vera after a
        restart for a 60 mm shift at the counter)."""
        speaker = trigger.speaker
        if speaker is None:
            return
        already = self._reach_at is not None and self._reach_at < at and speaker in self._reach
        if not already:
            self._waiting[speaker] = (trigger, at)

    def offer(self, observation: Observation, pending: Pending, received_at: float) -> None:
        """Offers the waiting arrivals of the people `observation` lets me talk to now, and remembers who that is
        and when."""
        reach = talkable(observation)
        for trigger in self.in_reach(reach, observation.at):
            pending.offer(trigger, observation.at, received_at)
        self._reach, self._reach_at = reach, observation.at

    def drop_waiting(self) -> int:
        """Forgets every arrival waiting for reach, unmarked, and says how many (pr-lm-daily-life D-LDL-6: a person who
        has fallen asleep is not consulted about an arrival they saw before, an interim measure until G-29)."""
        dropped = len(self._waiting)
        self._waiting.clear()
        return dropped

    def snapshot(self) -> GreetingsState:
        """Everything a greeting decision depends on, for a lockstep seat that resumes in a new process."""
        return GreetingsState(
            greeted=dict(self.greeted),
            waiting=[(trigger, at) for trigger, at in self._waiting.values()],
            reach=sorted(self._reach),
            reach_at=self._reach_at,
        )

    @staticmethod
    def restored(state: GreetingsState) -> Greetings:
        greetings = Greetings()
        greetings.greeted = dict(state.greeted)
        greetings._waiting = {
            trigger.speaker: (trigger, at)
            for trigger, at in state.waiting
            if trigger.speaker is not None
        }
        greetings._reach = set(state.reach)
        greetings._reach_at = state.reach_at
        return greetings

    def in_reach(self, talkable: set[EntityId], now_at: int) -> list[Trigger]:
        """The waiting arrivals of people I may talk to now, marked greeted at `now_at` and no longer waiting."""
        for person, (_, at) in list(self._waiting.items()):
            if now_at - at > GREETING_WAIT_S:
                del self._waiting[person]
        ready = [trigger for person, (trigger, _) in self._waiting.items() if person in talkable]
        for trigger in ready:
            assert trigger.speaker is not None
            del self._waiting[trigger.speaker]
            self.greeted[trigger.speaker] = now_at
        return ready


def talkable(observation: Observation) -> set[EntityId]:
    """The people the world offers me `talk` to now (an available affordance with that target)."""
    return {
        offer.target
        for offer in observation.affordances
        if offer.action_type == "talk" and offer.available and offer.target is not None
    }

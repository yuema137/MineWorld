"""The decision log, the counters, and logged-input replay (pr-s10-p6 §§5.11, 5.12, C10).

The log is JSON Lines: one `decision` line per consult (its inputs, its terminal record, and the answers the world
gave to each submit), one `scheduled` line per scheduled act submitted (`controller.scheduled`; no model is called
for it), and one `counters` line when asked. It holds no secret and no provider concept (I-P6-8): its
records are the controller's own types. Rotation keeps one older file, `<path>.1`, so 8 MiB per file bounds it.

`replay_log` re-runs every logged consult offline: a `ModelGateway` over a `ReplayBackend` on the cassette, a submit
that returns the logged answers, and a clock that never expires. It reports every key and every request that differs
from the log. A page the budget refused was never sent: it is refused again (#1145). A page that was sent and has no
recorded answer raises (`CassetteMiss`): a miss is never an outcome (R-P6-1).
"""

from __future__ import annotations

import json
import operator
import os
from collections import Counter, deque
from collections.abc import Callable, Iterable
from pathlib import Path
from typing import Annotated, Literal, cast

from mineworld_sdk.errors import MineWorldError
from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import Accepted, ActionRequest, ActionResult, Observation, Rejected
from mineworld_sdk.wire.frames import RefusalCode
from mineworld_sdk.wire.ids import (
    ActionId,
    ActionTypeIdField,
    EntityKey,
    EventId,
    EventIdField,
    WorldInstanceIdField,
)
from pydantic import Field

from mineworld_cognition.backend.canonical import cassette_key
from mineworld_cognition.backend.model import CognitionModel, CompletionRequest
from mineworld_cognition.budget import BudgetPolicy, BudgetRefusal, Limit, MemoryLedger
from mineworld_cognition.config import BUNDLED_RETRY, Layer, default_acts_after_words
from mineworld_cognition.controller.attributes import NO_ATTRIBUTES, SelfAttributes
from mineworld_cognition.controller.choice import json_object
from mineworld_cognition.controller.consult import (
    ConsultDeps,
    ConsultInput,
    ConsultLimits,
    ConsultRecord,
    LayerPolicies,
    NewestState,
    unsaid_for,
)
from mineworld_cognition.controller.deadline import Expiry
from mineworld_cognition.controller.failures import FailureRecord
from mineworld_cognition.controller.held_act import HeldActRecord
from mineworld_cognition.controller.parts import decide
from mineworld_cognition.controller.parts_choice import asks_words, unused_fields
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import MAX_OUTPUT_TOKENS, Trigger, shown_situation
from mineworld_cognition.controller.reasons import ToldReasons
from mineworld_cognition.controller.retry import BoundRetry, RetryRegistry
from mineworld_cognition.controller.scheduled import ScheduledRecord
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.controller.triggers import NotAnswered
from mineworld_cognition.gateway import Budget, Completed, GateOutcome, ModelGateway, Refused
from mineworld_cognition.memory.attribution import DEFAULT_LOCALE
from mineworld_cognition.memory.retention.host import PassReport
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.record import Cassette, CassetteMiss, ReplayBackend

MIB = 1024 * 1024
ROTATE_BYTES = 8 * MIB
"""One file's bound before rotation (§5.12) unless `[controller] decision_log_mib` sets another: two files are kept."""
REPLAY_CLOCK_S = 0.0
REPLAY_DEADLINE_S = 1.0e9
"""A replayed consult never expires: the log records outcomes, not wall time (§5.11)."""
SERVER_REFUSALS = frozenset({"rejected", "unavailable"})
"""The submit answers that the server gave a refusal (`server_refusals`, §5.12)."""


class DecisionInput(CognitionModel):
    """Everything a consult read: enough to run it again (§5.11, the logged-input replay)."""

    persona: Persona
    situation: Situation
    """The situation the first prompt showed, each offer under the number the model read. A re-ask can show a later one,
    which is not kept. Rows from before #1089 (`shuffle_people`) hold another order; read the situation with `shown`."""
    memory: MemorySection
    trigger: Trigger
    observation: Observation
    attributes: SelfAttributes = Field(
        default=NO_ATTRIBUTES, exclude_if=lambda value: value == NO_ATTRIBUTES
    )
    """Who I am and how I speak (S30-f §5.6); empty in a log written before them, and then left out."""
    shuffle_people: bool = Field(default=False, exclude_if=lambda value: not value)
    """Only in rows from before #1089, whose consult showed its people and person-targeted offers in a drawn order
    (`[controller] shuffle_people`, G-13): `situation` holds the order **before** the draw, so the number of an answer
    names another offer there. A reader of that time draws the order again when it finds this, so a row whose
    `situation` is already drawn must never carry it: it would be drawn twice, and nothing would tell."""
    as_shown: bool = Field(default=False, exclude_if=lambda value: not value)
    """With `[controller] shuffle_people`: `situation` is in the drawn order, as the prompt showed it (#1089). Left out
    when false, so a log without the switch reads as before."""
    open_choice: bool = Field(default=False, exclude_if=lambda value: not value)
    """Whether the rules left the choice to the person (`[controller] open_choice`). `situation`
    holds the places as the prompt listed them. Left out when false."""
    speech_rule: str | None = Field(default=None, exclude_if=lambda value: value is None)
    """The rule the words were judged by (`said.SPEECH_RULE`); absent from a log written before it had a name."""
    name_check: bool = Field(default=False, exclude_if=lambda value: not value)
    """Whether words were checked for the name of nobody: the switch, and a rule for the seat's language."""
    locale: str = Field(default=DEFAULT_LOCALE, exclude_if=lambda value: value == DEFAULT_LOCALE)
    """The seat's language, for a reader of its words."""
    to_fill: str = Field(default="", exclude_if=lambda value: not value)
    """The fillers' section the prompt showed (`prompt.to_fill_text`); nothing else in the log holds it."""
    words_with_act: bool = Field(default=False, exclude_if=lambda value: not value)
    """Whether the answer might hold words and an act (`parts`). Left out when false."""
    acts_after_words: tuple[ActionTypeIdField, ...] = Field(
        default_factory=default_acts_after_words,
        exclude_if=lambda value: value == default_acts_after_words(),
    )
    """The kinds of act that waited for the words (`[controller] acts_after_words`). Left out at the default."""
    answer_tokens: int = Field(
        default=MAX_OUTPUT_TOKENS, exclude_if=lambda value: value == MAX_OUTPUT_TOKENS
    )
    """The most tokens of one answer. Left out at the default."""
    unmet: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """What the prompt said of the last decision's halves that did not happen."""
    reasons: ToldReasons | None = Field(default=None, exclude_if=lambda value: value is None)
    """With `[controller] keep_reasons`: the person's own reasons that the prompt said, `{}` when there were none. The
    `why` they answered with stands in the attempt's text. Left out without the switch."""

    def shown(self, seat: EntityKey) -> Situation:
        """The situation as `seat`'s first prompt showed it, for a row of any age: a drawn one is not drawn again."""
        if not self.shuffle_people:
            return self.situation
        return shown_situation(seat, self.trigger, self.situation)


def _nothing_said(value: tuple[object, ...]) -> bool:
    return not value


def _no_instance(value: object) -> bool:
    return value is None


class DecisionRecord(CognitionModel):
    kind: Literal["decision"] = "decision"
    seat: str
    consult: int = Field(ge=1)
    input: DecisionInput
    record: ConsultRecord
    answers: tuple[str, ...]
    """The world's answer to each submit, in order: `accepted`, `rejected`, `unavailable`, or `refused:<code>`."""
    said: tuple[EventIdField, ...] = Field(default=(), exclude_if=_nothing_said)
    """The events the world accepted for this consult's request (§11.20): what links a line I said back to the
    recalls I cited for it (`controller.provenance`). Left out when empty, so older logs parse unchanged."""
    world_instance: WorldInstanceIdField | None = Field(default=None, exclude_if=_no_instance)
    """The world instance the consult ran in (red team 565-attrA): event ids restart in a fresh world, so `said`
    means something only within its instance. Left out when unknown, so older logs parse unchanged."""


class Counters(CognitionModel):
    """The per-seat counters of §5.12, every field a non-negative integer. Never a world fact.

    `breaker_trips`, `stale_triggers` and `handbacks` are events of the seat runner, not of a consult, so
    `counters_from` leaves them at zero; the runner counts them itself (C11).
    """

    kind: Literal["counters"] = "counters"
    consults: int = Field(ge=0, default=0)
    acted: int = Field(ge=0, default=0)
    chose_nothing: int = Field(ge=0, default=0)
    invalid_answers: int = Field(ge=0, default=0)
    retries_transport: int = Field(ge=0, default=0)
    retries_content: int = Field(ge=0, default=0)
    retries_semantic: int = Field(ge=0, default=0)
    fallbacks: int = Field(ge=0, default=0)
    budget_refusals: int = Field(ge=0, default=0)
    """Consults a `[budgets]` ceiling refused before any call (outcome `budget`); also counted in `fallbacks`."""
    breaker_trips: int = Field(ge=0, default=0)
    timeouts: int = Field(ge=0, default=0)
    server_refusals: int = Field(ge=0, default=0)
    frame_refusals: int = Field(ge=0, default=0)
    stale_triggers: int = Field(ge=0, default=0)
    superseded_triggers: int = Field(ge=0, default=0)
    preempted_consults: int = Field(ge=0, default=0)
    """Consults abandoned because a person's newer words superseded their trigger (`Pending.unless_preempted`)."""
    """Triggers lost while waiting (`triggers.Pending.offer`): displaced by a newer one, or of another kind and
    dropped behind a person's words. A line that lost its turn is counted below, by reason (`triggers.Unasked`)."""
    unasked_full: int = Field(ge=0, default=0)
    """Lines spoken to the seat never consulted because `speakers_waiting` other people's lines waited already."""
    unasked_ended: int = Field(ge=0, default=0)
    """Lines whose conversation had ended when their turn came."""
    unasked_moved_on: int = Field(ge=0, default=0)
    """Lines whose turn came after the seat had set out or fallen asleep."""
    unasked_superseded: int = Field(ge=0, default=0)
    """Lines whose speaker had spoken again when their turn came, so an answer would have been dropped."""
    suppressed_closed: int = Field(ge=0, default=0)
    """Lines spoken to the seat not consulted because the world parted the pair (pr-conversation-closings G4)."""
    suppressed_repeat: int = Field(ge=0, default=0)
    """Repeated lines not consulted once the conversation held a closing section (G5)."""
    suppressed_budget: int = Field(ge=0, default=0)
    """Lines not consulted past the conversation's consult budget (`consult_minutes`, D-CC-10)."""
    dropped: int = Field(ge=0, default=0)
    unsaid_names: int = Field(ge=0, default=0)
    unsaid_identifiers: int = Field(ge=0, default=0)
    """Lines not said because they named nobody, twice (`pr-spoken-claims.md` §3.1). Not in `chose_nothing`."""
    dropped_words: int = Field(ge=0, default=0)
    """Two-part decisions (`parts`) whose act stood while their words were dropped as stale or superseded."""
    unused_field: int = Field(ge=0, default=0)
    """Fields of an answer that belong to nothing it chose, such as an offer beside a `say`: ignored, never refused.
    Counted for every seat, so that runs with and without `words_with_act` compare."""
    reply_out_of_reach: int = Field(ge=0, default=0)
    """Consults raised by a line whose speaker had left the seat's reach when the line ended (`reach.Reach`). Counted
    by the runner."""
    held_replies: int = Field(ge=0, default=0)
    """Lines spoken to the seat whose reply waited for the line in flight to end (CC-d §4.4): a decided line held
    by the hosted seat, a consult held to the line's end by the lockstep seat. Counted by the runner."""
    dropped_held: int = Field(ge=0, default=0)
    """Of those, the ones dropped as stale before they were said (#821): the conversation ended, or the seat set
    out or fell asleep. A hosted one is also a `dropped` consult (cause `stale-hold`)."""
    asleep_dropped: int = Field(ge=0, default=0, exclude_if=lambda value: not value)
    """Only in logs from before `ARC-408`: arrivals not consulted because I was asleep. A sleeper no longer learns of
    them, so nothing counts them and it is not written."""
    handbacks: int = Field(ge=0, default=0)
    unconfirmed_leaves: int = Field(ge=0, default=0)
    """Gives-back (`leave`) the server did not confirm (pr-p6-unconfirmed-leave.md, #709): at a handback or at a
    shutdown. The resume secret is kept, so the held seat is re-taken; counted by the runner, as `handbacks` is."""
    model_calls: int = Field(ge=0, default=0)
    """Calls that reached a backend; a budget refusal and a `queue_timeout` (no slot in time) are not counted."""
    scope_defects: int = Field(ge=0, default=0)
    """Memory scopes withheld from a consult (pr-s28c §5.8): counted by the runner, as `handbacks` is."""
    never_offered: tuple[ActionTypeIdField, ...] = Field(default=(), exclude_if=operator.not_)
    """Kinds that this configuration's `acts_after_words` names and the world did not offer while the seat ran."""
    told: dict[str, dict[str, int]] = Field(
        default_factory=dict[str, dict[str, int]], exclude_if=operator.not_
    )
    """With `[controller] notice_told`, by kind of fact: how many were `told` to a model that answered, how many times one
    `raised` a thought or `joined` another, and how many still wait (`waits`, `told.Told`). Left out when there is nothing."""


class ScopeDefectRecord(CognitionModel):
    """A memory scope withheld from one consult (pr-s28c §5.8, QS28c-3): written before the consult's own
    line. It names the scope and the error's class and message, never a gist or a parameter value."""

    kind: Literal["scope-defect"] = "scope-defect"
    seat: str
    consult: int = Field(ge=1)
    scope: str
    error: str


class ScopeChangeRecord(CognitionModel):
    """The seat's memory stack changed since its home last bound it (pr-s28d §5.9, F-S28d-11): written once
    at seat open, before the first consult. Each removed scope is the step's `scope-removed:<id>`; each added
    scope was rebuilt from the held facts."""

    kind: Literal["scope-change"] = "scope-change"
    seat: str
    added: tuple[str, ...]
    removed: tuple[str, ...]
    rebuilt_rows: int = Field(ge=0)


class PassLine(CognitionModel):
    """One retention pass of the seat (pr-s28f §5.7, the D-P6b-36 follow-up): every `PassReport` field, and the
    seat. Counts, sizes, the policy's id and the trigger's event key only: never a gist or a name (I-P6-8)."""

    kind: Literal["pass"] = "pass"
    seat: str
    day: int
    policy: str
    outcome: str
    cause: str
    trigger: str
    kept: int
    merged: int
    dropped: int
    forced: int
    bytes_before: int
    bytes_after: int
    forgotten_ranges: int
    model_decisions: int
    fallback_decisions: int
    prose_contradictions: int

    @staticmethod
    def of(seat: str, report: PassReport) -> PassLine:
        return PassLine(
            seat=seat,
            day=report.day,
            policy=report.policy,
            outcome=report.outcome,
            cause=report.cause,
            trigger=report.trigger,
            kept=report.kept,
            merged=report.merged,
            dropped=report.dropped,
            forced=report.forced,
            bytes_before=report.bytes_before,
            bytes_after=report.bytes_after,
            forgotten_ranges=report.forgotten_ranges,
            model_decisions=report.model_decisions,
            fallback_decisions=report.fallback_decisions,
            prose_contradictions=report.prose_contradictions,
        )


class UnaskedRecord(CognitionModel):
    """One line spoken to the seat that ended without a decision of its own, so that every line can be accounted for: a
    `decision` names it as its trigger, or this row does. A `preempted` line may still have been answered: its reply was
    sent before the speaker's newer words arrived. A lockstep seat resumed at an instant it had begun steps that instant
    again and may repeat a row; `event` tells them apart. The line being asked about and the lines still waiting when
    the process ends have none."""

    kind: Literal["unasked"] = "unasked"
    seat: str
    event: EventIdField
    """The `spoke` fact."""
    reason: NotAnswered


LogLine = Annotated[
    DecisionRecord
    | Counters
    | ScopeDefectRecord
    | ScopeChangeRecord
    | PassLine
    | ScheduledRecord
    | HeldActRecord
    | UnaskedRecord,
    Field(discriminator="kind"),
]


def counters_from(records: Iterable[DecisionRecord]) -> Counters:
    """Counts recomputed from the consult records alone (AP6-13 checks the status line against this)."""
    counts = {
        name: 0 for name in Counters.model_fields if name not in ("kind", "told", "never_offered")
    }
    for item in records:
        result = item.record
        counts["consults"] += 1
        # One attempt per model call, except a budget refusal and a call whose bound ended while it waited for an
        # in-flight slot (no call made), and a disconnect (a call made, and its submit failed before any attempt
        # was written, so it is counted here).
        calls = [a for a in result.attempts if a.failure is None or not _uncalled(a.failure)]
        counts["model_calls"] += len(calls) + (1 if result.outcome == "disconnected" else 0)
        if result.outcome == "acted":
            counts["acted"] += 1
        unsaid = unsaid_for(result)
        if unsaid == "unknown_name":
            counts["unsaid_names"] += 1
        elif unsaid == "leak":
            counts["unsaid_identifiers"] += 1
        elif result.outcome == "chose":
            counts["chose_nothing"] += 1
        if result.outcome == "dropped":
            counts["dropped"] += 1
        elif any(part.part == "words" and part.end == "dropped" for part in result.parts):
            counts["dropped_words"] += 1
        counts["unused_field"] += _unused(item)
        if result.outcome in ("fell_back", "budget", "disconnected"):
            counts["fallbacks"] += 1
        if "budget" in (result.outcome, result.stopped_by):
            counts["budget_refusals"] += 1
        if "frame" in (result.cause, result.stopped_by):
            counts["frame_refusals"] += 1
        if "deadline" in (result.cause, result.stopped_by):
            counts["timeouts"] += 1
        for layer, field in (
            ("transport", "retries_transport"),
            ("content", "retries_content"),
            ("semantic", "retries_semantic"),
        ):
            used = sum(1 for attempt in result.attempts if attempt.layer == layer)
            counts[field] += max(0, used - 1)
        for attempt in result.attempts:
            if attempt.failure is None:
                continue
            if attempt.failure.reason in ("timeout", "queue_timeout"):
                counts["timeouts"] += 1
            if attempt.failure.cls == "content":
                counts["invalid_answers"] += 1
        counts["server_refusals"] += sum(1 for answer in item.answers if answer in SERVER_REFUSALS)
    return Counters.model_validate({"kind": "counters", **counts})


def _unused(item: DecisionRecord) -> int:
    """`unused_field` of one decision, over every answer that could be read."""
    shown = item.input.shown(EntityKey(item.seat))
    read = (json_object(attempt.text or "") for attempt in item.record.attempts)
    return sum(len(unused_fields(answer, shown.offers)) for answer in read if answer is not None)


class DecisionLog:
    """Appends JSON Lines to `path`, rotating to `<path>.1` when a line would pass `rotate_bytes`."""

    def __init__(self, path: Path, rotate_bytes: int = ROTATE_BYTES) -> None:
        self._path = path
        self._rotate_bytes = rotate_bytes

    def append(self, record: DecisionRecord) -> None:
        self._write(record.model_dump_json())

    def counters(self, counters: Counters) -> None:
        self._write(counters.model_dump_json())

    def scope_defect(self, record: ScopeDefectRecord) -> None:
        self._write(record.model_dump_json())

    def scope_change(self, record: ScopeChangeRecord) -> None:
        self._write(record.model_dump_json())

    def unasked(self, record: UnaskedRecord) -> None:
        self._write(record.model_dump_json())

    def scheduled(self, record: ScheduledRecord) -> None:
        """One scheduled act submitted, with the world's answer (`pr-scheduled-acts.md` §4.3)."""
        self._write(record.model_dump_json())

    def held_act(self, record: HeldActRecord) -> None:
        self._write(record.model_dump_json())

    def passes(self, seat: str, reports: Iterable[PassReport]) -> None:
        """One `pass` line per retention pass, in order."""
        for report in reports:
            self._write(PassLine.of(seat, report).model_dump_json())

    def _write(self, line: str) -> None:
        encoded = (line + "\n").encode("utf-8")
        if self._path.exists() and self._path.stat().st_size + len(encoded) > self._rotate_bytes:
            os.replace(self._path, Path(f"{self._path}.1"))
        with self._path.open("ab") as file:
            file.write(encoded)


def read_decisions(path: Path) -> list[DecisionRecord]:
    """The decision lines of one log file, in order (counters lines are skipped)."""
    records: list[DecisionRecord] = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line:
            continue
        loaded: object = json.loads(line)
        if isinstance(loaded, dict) and cast(dict[str, object], loaded).get("kind") == "decision":
            # Lax only for JSON's lists-for-tuples; every bound and every extra-key rule still applies.
            records.append(DecisionRecord.model_validate(loaded, strict=False))
    return records


class ReplayReport(CognitionModel):
    checked: int = Field(ge=0)
    mismatches: tuple[str, ...]


async def replay_log(
    log_path: Path, cassette_path: Path, *, gateway: ModelGateway | None = None
) -> ReplayReport:
    """Re-runs every logged consult over the cassette and reports each key or request that differs.

    `gateway` replaces the default replay gateway with one an operator's configuration built
    (`build_router` in `replay` mode), so the `AC-4` swap is the same replay under another backend binding
    (S10 P7, IC-6). It is closed here, as the default one is."""
    if gateway is None:
        gateway = ModelGateway(
            ReplayBackend(Cassette.load(cassette_path)),
            Budget.of(
                BudgetPolicy(calls_per_wall_hour=1_000_000, tokens_per_wall_day=1_000_000_000),
                MemoryLedger(),
                _Frozen(),
            ),
        )
    mismatches: list[str] = []
    checked = 0
    try:
        for logged in read_decisions(log_path):
            checked += 1
            problem = await _problem(gateway, logged)
            if problem is not None:
                mismatches.append(f"consult {logged.consult} of {logged.seat}: {problem}")
    finally:
        await gateway.aclose()
    return ReplayReport(checked=checked, mismatches=tuple(mismatches))


class _Frozen:
    """A clock that never moves: a replayed call is never rate-limited by wall time."""

    def now(self) -> int:
        return int(REPLAY_CLOCK_S)


async def _problem(gateway: ModelGateway, logged: DecisionRecord) -> str | None:
    """How the replayed consult differs from the logged one, or `None`.

    Words that nobody may say are asked for once more only when the budget has room (`ConsultDeps.affordable`), and the
    log does not say when it had none. So a consult that does not come out as logged with room is replayed without, and
    fits if that gives the log. If neither does, the difference with room is reported or raised. A day that did not ask
    because the rule for asking was another one then looks the same."""
    asked = False
    given: _Given = {}

    async def replayed(room: bool) -> str | None:
        def affordable(_request: CompletionRequest) -> bool:
            nonlocal asked
            asked = True
            return room

        return _differs(logged.record, await _replay_one(gateway, logged, affordable, given))

    async def fits_without_room() -> bool:
        try:
            return asked and await replayed(False) is None
        except CassetteMiss:
            return False

    try:
        problem = await replayed(True)
    except CassetteMiss:
        if await fits_without_room():
            return None
        raise
    return None if problem is None or await fits_without_room() else problem


_Given = dict[tuple[str, int], GateOutcome]
"""What the recording answered to a page of the consult, the first time, the second and so on. It gives each answer once,
and a consult replayed again needs the same ones."""


async def _replay_one(
    gateway: ModelGateway,
    logged: DecisionRecord,
    affordable: Callable[[CompletionRequest], bool],
    given: _Given,
) -> ConsultRecord:
    answers = deque(logged.answers)
    held = any(part.end == "held" for part in logged.record.parts)
    """The act was the consult's last request: refused while my line went on, or not even sent, since the offers of that
    moment, which the log does not hold, said so already."""
    seat = EntityKey(logged.seat)
    inputs = logged.input
    shown = inputs.shown(
        seat
    )  # so the consult draws no order of its own (`shuffle_people` stays off below)

    words = _LoggedWords(logged.record)
    budget = _LoggedBudget(logged.record)

    async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
        outcome = budget.refuses(request)
        page = budget.page(request)
        if outcome is None:
            outcome = given.get(page) or await gateway.complete(seat, request, timeout_s=timeout)
            given[page] = outcome
        words.asked(request, outcome)
        return outcome

    async def submit(request: ActionRequest) -> Answered | RefusedRequest:
        """Answers with the logged kind of answer. The consult branches on the kind alone, so the replayed
        rejection code is a placeholder: the log records kinds, and the requests and outcomes are what is compared."""
        answer = answers.popleft() if answers else ("rejected" if held else "accepted")
        words.sent(request)
        if answer == "accepted":
            result: ActionResult = Accepted.model_validate({"accepted": {"events": []}})
        elif answer == "unavailable":
            result = "unavailable"
        elif answer == "rejected":
            result = Rejected.model_validate({"rejected": "busy"})
        elif answer.startswith("refused:"):
            return RefusedRequest(
                code=cast(RefusalCode, answer.removeprefix("refused:")), detail=None
            )
        else:
            raise MineWorldError(f"logged answer {answer} is not one the log writes")
        return Answered(action_id=ActionId("1"), result=result)

    # The re-ask notes the consult logged, in order (FR-1 §4.6): the replayed rejection is a placeholder, so the
    # note is replayed from the log rather than recomputed from it.
    notes = iter(refusal_notes(logged.record))

    def refusal(answer: Answered) -> str:
        # A log written before the relay logged no note; its re-ask said `rejected` or `unavailable`.
        logged_note = next(notes, None)
        if logged_note is not None:
            return logged_note
        return "unavailable" if answer.result == "unavailable" else "rejected"

    async def line_ends(_events: tuple[EventId, ...]) -> int | None:
        return inputs.observation.at + 1 if held and not answers else None

    deps = ConsultDeps(
        ask=ask,
        line_ends=line_ends,
        newest=lambda: NewestState(situation=shown, observation=inputs.observation),
        refusal=refusal,
        # The pre-submit check read live state the log does not hold; its verdict is the logged outcome: a
        # consult logged `dropped` was superseded at submit time (S10 P7 F-P7-6).
        current=lambda: logged.record.outcome != "dropped" and not words.dropped(),
        submit=submit,
        must_wait=lambda _proposal: words.waited,
        settle=submit,
        clock=lambda: REPLAY_CLOCK_S,
        sleep=_no_sleep,
        policies=_bundled(),
        limits=ConsultLimits(expiry=Expiry.after(REPLAY_CLOCK_S, REPLAY_DEADLINE_S), max_calls=5),
        affordable=affordable,
    )
    return await decide(
        ConsultInput(
            seat=seat,
            persona=inputs.persona,
            situation=shown,
            memory=inputs.memory,
            trigger=inputs.trigger,
            attributes=inputs.attributes,
            open_choice=inputs.open_choice,
            name_check=inputs.name_check,
            locale=inputs.locale,
            words_with_act=inputs.words_with_act,
            acts_after_words=frozenset(inputs.acts_after_words),
            answer_tokens=inputs.answer_tokens,
            unmet=inputs.unmet,
            reasons=inputs.reasons,
        ),
        deps,
    )


def refusal_notes(record: ConsultRecord) -> tuple[str, ...]:
    """What the world refused the consult's requests with, in order, as its re-asks showed it. The Controller's own
    refusals carry no note, and neither does a log written before #861."""
    return record.refusals or tuple(
        attempt.failure.note
        for attempt in record.attempts
        if attempt.failure is not None and attempt.failure.note is not None
    )


class _LoggedWords:
    """When a two-part decision's words were dropped, and whether its act was sent first: live state the log holds only
    by its outcome (`ConsultRecord.parts`), found again by where the replay stands."""

    def __init__(self, record: ConsultRecord) -> None:
        self._part = next((part for part in record.parts if part.part == "words"), None)
        self._tries = 0
        self._sent = False
        self.waited = bool(record.parts) and record.parts[0].part == "act"

    def asked(self, request: CompletionRequest, outcome: GateOutcome) -> None:
        if isinstance(outcome, Completed) and asks_words(request):
            self._tries += 1

    def sent(self, request: ActionRequest) -> None:
        self._sent |= self._part is not None and request == self._part.request

    def dropped(self) -> bool:
        part = self._part
        if part is None or part.end != "dropped" or self._tries < part.tries:
            return False
        return part.request is None or self._sent


class _LoggedBudget:
    """Which pages of a consult the budget kept from the model, by its attempts: no recording holds an answer to them."""

    def __init__(self, record: ConsultRecord) -> None:
        self._keys = [attempt.key for attempt in record.attempts]
        # A refusal ends the consult, so it is the last attempt or there is none.
        last = record.attempts[-1].failure if record.attempts else None
        self._refused = last if last is not None and last.cls == "budget" else None
        self._asked: Counter[str] = Counter()

    def refuses(self, request: CompletionRequest) -> Refused | None:
        """The logged refusal, when this is the page it met. The same page may have been sent before it: a call that
        failed on the way is made again word for word."""
        key = str(cassette_key(request))
        self._asked[key] += 1
        if (
            self._refused is None
            or key != self._keys[-1]
            or self._asked[key] < self._keys.count(key)
        ):
            return None
        limit = cast(Limit, self._refused.reason)
        return Refused(BudgetRefusal(limit=limit, spent=0, asked=0, ceiling=0))

    def page(self, request: CompletionRequest) -> tuple[str, int]:
        """The page asked last, and the how-manieth time it was."""
        key = str(cassette_key(request))
        return key, self._asked[key]


async def _no_sleep(seconds: float) -> None:
    return None


def _bundled() -> LayerPolicies:
    def bind(layer: Layer) -> BoundRetry:
        default = BUNDLED_RETRY[layer]
        return RetryRegistry.installed().bind(default.policy, dict(default.parameters), layer)

    return LayerPolicies(
        transport=bind("transport"), content=bind("content"), semantic=bind("semantic")
    )


def _differs(logged: ConsultRecord, replayed: ConsultRecord) -> str | None:
    logged_keys = [attempt.key for attempt in logged.attempts]
    replayed_keys = [attempt.key for attempt in replayed.attempts]
    if logged_keys != replayed_keys:
        return "cassette keys differ"
    if logged.outcome != replayed.outcome:
        return f"outcome {replayed.outcome} != logged {logged.outcome}"
    if logged.request != replayed.request:
        return "the request differs"
    if [(p.part, p.request, p.end) for p in logged.parts] != [
        (p.part, p.request, p.end) for p in replayed.parts
    ]:
        return "a half of the decision differs"
    return None


def _uncalled(failure: FailureRecord) -> bool:
    """An attempt that reached no backend: a budget refusal, or a bound that ended in the slot queue."""
    return failure.cls == "budget" or failure.reason == "queue_timeout"

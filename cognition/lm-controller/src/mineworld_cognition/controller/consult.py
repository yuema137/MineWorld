"""The layered consult engine (pr-s10-p6 §§5.5.3, 5.6, C9).

`consult` is a pure function of its input and its dependencies: every model call goes through `deps.ask`, every
submit through `deps.submit`, every sleep through `deps.sleep`, and jitter is seeded per (seat, trigger, layer). It
never submits an unvalidated proposal (`ARC-72`). It ends in exactly one terminal outcome:

    acted        a request was submitted and accepted
    chose        the proposal was "nothing" (valid), or its words were refused for a name or an identifier and are not
                 said (cause `unknown_name` or `leak`, `pr-spoken-claims.md` §3.1): nobody speaks or acts for the
                 person instead, however the consult then ended (`_unsaid`)
    fell_back    a layer ran out, a failure was not retryable, the cap or the deadline was hit (cause given)
    budget       the gateway refused the call (not retried, not counted by the breaker)
    disconnected the seat ended or was lost mid-consult (not counted by the breaker)
    dropped      a newer line arrived before the submit, or a held line went stale (cause `stale-hold`), so the
                 proposal is not sent (not counted)
    stale        the deadline passed before any request reached the model: nothing was asked (not counted, no handback)

The deadline is the trigger's absolute `Expiry` (`deadline.py`): no model call and no submit begins at or after it, and
an answer that arrives at or after it is not acted on. A consult whose deadline passes before any request reached the
model ends `stale` (cause `deadline`): the trigger aged out and nothing failed, so the runner counts it among its stale
triggers, logs no decision and keeps the seat (operator, 2026-12-12, #821). "Reached" is decided by the attempts, not
by the call count: an attempt that ended in the slot queue (`queue_timeout`) or was refused by the budget sent nothing,
so a stall between the deadline check and the send is still `stale` (#822 review R1). Once a request was sent, the
deadline ends the consult `fell_back` with cause `deadline`. The runner hands a seat back after `STALE_STREAK`
consecutive `stale` consults (`stale_streak_record`, cause `stale-streak`; operator, 2026-12-12).

A decided line to someone who holds the floor is held first (`ConsultDeps.hold`, CC-d §4.4): the seat waits for an
observation at or after the line in flight's end, never for wall time, and the request is then built against the
newest observation. The wall seconds spent holding do not spend the deadline: they are added to what remains of it.
A held line the stale-trigger rule (#821) finds stale is `dropped` with cause `stale-hold`.

A frame refusal (`paused`) is `fell_back` with cause `frame`, which the breaker does not count. A `rate_limited`
refusal is the one exception: the same request is sent again after the transport layer's wait (D-P6b-35).
"""

from __future__ import annotations

import hashlib
import random
from collections.abc import Awaitable, Callable
from dataclasses import dataclass, field, replace
from functools import partial
from typing import Literal

from mineworld_sdk.errors import MineWorldError
from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import (
    Accepted,
    ActionRequest,
    Observation,
    Rejected,
    SystemRejection,
    Wording,
)
from mineworld_sdk.wire.ids import ActionTypeId, EntityKey, EventId, EventIdField
from pydantic import Field

from mineworld_cognition.backend.canonical import cassette_key
from mineworld_cognition.backend.model import CognitionModel, CompletionRequest
from mineworld_cognition.config import default_acts_after_words
from mineworld_cognition.controller.attributes import NO_ATTRIBUTES, SelfAttributes
from mineworld_cognition.controller.breaker import BreakerOutcome
from mineworld_cognition.controller.choice import ContentFailure, SocialChoice, parse_choice
from mineworld_cognition.controller.deadline import EXPIRED, Expired, Expiry
from mineworld_cognition.controller.failures import (
    RATE_LIMITED,
    FailureRecord,
    from_content,
    from_gate,
    from_refused,
    from_semantic,
)
from mineworld_cognition.controller.fill.base import Fillable
from mineworld_cognition.controller.held_act import HeldAct
from mineworld_cognition.controller.intent import SemanticFailure, build
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import (
    MAX_OUTPUT_TOKENS,
    Feedback,
    Reask,
    Replan,
    Trigger,
    build_request,
    shown_situation,
)
from mineworld_cognition.controller.reasons import Sending, ToldReasons
from mineworld_cognition.controller.retry import BoundRetry
from mineworld_cognition.controller.said import checks_names, invented_name
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.controller.validate import (
    End,
    Fill,
    Proposal,
    Say,
    Unattributed,
    validate,
)
from mineworld_cognition.gateway import Completed, Failed, GateOutcome, Refused
from mineworld_cognition.memory.attribution import DEFAULT_LOCALE
from mineworld_cognition.memory.retrieve import MemorySection

LAYERS = ("transport", "content", "semantic")
Layer = Literal["transport", "content", "semantic"]
ConsultOutcome = Literal[
    "acted", "chose", "fell_back", "budget", "disconnected", "dropped", "stale"
]
Cause = Literal[
    "transport",
    "content",
    "semantic",
    "deadline",
    "cap",
    "budget",
    "disconnected",
    "frame",
    "stale-streak",
    "stale-hold",
    "unknown_name",
    "leak",
]
UNSAID: tuple[Literal["unknown_name", "leak"], ...] = ("unknown_name", "leak")
"""The refusals of the words themselves: after one of them the fallback is not asked for the decision."""


@dataclass(frozen=True)
class NewestState:
    """The newest situation and observation, read at the moment of a rebuild or of the intent (step-17 §3.6)."""

    situation: Situation
    observation: Observation


@dataclass(frozen=True)
class ConsultLimits:
    expiry: Expiry
    """The trigger's absolute deadline on `ConsultDeps.clock`; the consult never starts a fresh one."""
    max_calls: int


@dataclass(frozen=True)
class LayerPolicies:
    transport: BoundRetry
    content: BoundRetry
    semantic: BoundRetry


@dataclass(frozen=True)
class ConsultDeps:
    ask: Callable[[CompletionRequest, float], Awaitable[GateOutcome]]
    """The gateway call, with the remaining deadline as its timeout."""
    newest: Callable[[], NewestState]
    current: Callable[[], bool]
    """False when a newer line from the trigger's speaker arrived after the consult's basis (dropped)."""
    submit: Callable[[ActionRequest], Awaitable[Answered | RefusedRequest | Expired]]
    """`Expired` when the expiry passed before the request could be sent (checked under the submit lock)."""
    clock: Callable[[], float]
    """Monotonic wall seconds."""
    sleep: Callable[[float], Awaitable[None]]
    policies: LayerPolicies
    limits: ConsultLimits
    refusal: Callable[[Answered], str] = lambda answer: refusal_note(answer, None)
    """What the re-ask says a refused answer was refused with (`refusal_note`): a host passes the seat's reader of
    a refusal wording; a log replay passes the note it logged."""
    affordable: Callable[[CompletionRequest], bool] = lambda _request: True
    """The gateway's ledger precheck for one more call, made without calling (B2 §4): asked before a re-ask that the
    consult can end without (`reask_once`). Always true without a ledger."""
    hold: Callable[[Proposal], Awaitable[float | None]] = lambda _proposal: _unheld()
    """Waits, before the request is built, until a decided line may be said (CC-d §4.4): the wall seconds it held,
    which the deadline does not count, or `None` when the held line went stale (#821). Holds nothing by default."""
    must_wait: Callable[[Proposal], bool] = lambda _proposal: False
    """Two halves (`parts`): whether `hold` would wait for these words, so that an act beside them goes first."""
    settle: Callable[[ActionRequest], Awaitable[Answered | RefusedRequest]] = lambda _request: (
        _unsettled()
    )
    """Two halves: sends an act that waited for the words, whatever the deadline says."""
    begun: Callable[[], None] = lambda: None
    """Two halves: an act was decided, so the consult is no longer abandoned for newer words; only its words are."""
    line_ends: Callable[[tuple[EventId, ...]], Awaitable[int | None]] = lambda _events: _untimed()
    """Two halves: the world second my line ends, by my own `spoke` fact among the events its request caused; `None`
    when that is not known."""
    hold_act: Callable[[HeldAct], None] = lambda _held: None
    """Two halves: takes the act that the world would not have while my line goes on (`held_act`)."""
    sending: Callable[[Sending], None] = lambda _sending: None
    """Told of each request just before it is sent, and why (D-DA-2). Only for a consult with `reasons`."""


async def _unheld() -> float | None:
    return 0.0


async def _untimed() -> int | None:
    return None


async def _unsettled() -> Answered | RefusedRequest:
    raise NotImplementedError("a host of a two-part seat says how a waiting act is sent (`settle`)")


@dataclass(frozen=True)
class ConsultInput:
    seat: EntityKey
    persona: Persona
    situation: Situation
    memory: MemorySection
    trigger: Trigger
    attributes: SelfAttributes = NO_ATTRIBUTES
    fillables: tuple[Fillable, ...] = ()
    """The fillers listed for this consult's observation (S31-d §5.8); none, and the consult is as before."""
    locale: str = DEFAULT_LOCALE
    """The seat's locale: it selects the attribution checks' stop list (B2 §2, Q4)."""
    shuffle_people: bool = False
    """Show the people lists in a seeded per-consult order (`[controller] shuffle_people`, G-13); off by default."""
    open_choice: bool = False
    """The rules leave the choice to the person (`[controller] open_choice`); off by default."""
    name_check: bool = True
    """Refuse words that name nobody the person was shown (`[controller] name_check`), where the locale has a rule."""
    words_with_act: bool = False
    """An answer may hold words and an act (`[controller] words_with_act`): the seat consults through `parts`."""
    acts_after_words: frozenset[ActionTypeId] = field(
        default_factory=lambda: frozenset(default_acts_after_words())
    )
    """Two halves: the kinds of act that wait until the words are settled (`[controller] acts_after_words`)."""
    answer_tokens: int = MAX_OUTPUT_TOKENS
    """The most tokens of one answer (`[controller] answer_tokens`)."""
    unmet: tuple[str, ...] = ()
    """What of the last decision did not happen, and why (`parts.unmet_after`): said in this prompt, and in no other."""
    reasons: ToldReasons | None = None
    """The person's own reasons that this prompt says (`[controller] keep_reasons`, D-DA-2); `None` with the switch off,
    and then none is asked for either."""

    @property
    def checks_names(self) -> bool:
        return self.name_check and checks_names(self.locale)

    def for_names(self) -> ConsultInput:
        """This input as the name check reads it: a name the person made up in a reason is not known from reading it."""
        if self.reasons is None:
            return self
        lines = tuple(
            line.model_copy(update={"reason": None})
            if line.reason is not None and line.reason.invented
            else line
            for line in self.memory.lines
        )
        memory = self.memory.model_copy(update={"lines": lines})
        return replace(self, reasons=self.reasons.known(), memory=memory)

    def sending(
        self, request: ActionRequest, proposal: Proposal, why: str | None, shown: str | None
    ) -> Sending:
        """`shown`: everything the person was shown, for the name check; `None` where names are not checked."""
        return Sending(
            request=request,
            why=why,
            invented=why is not None
            and shown is not None
            and invented_name(why, shown, self.locale) is not None,
            recalls=proposal.recalls if isinstance(proposal, Say | End | Fill) else (),
            speech=isinstance(proposal, Say | End),
        )


class AttemptRecord(CognitionModel):
    layer: Literal["transport", "content", "semantic", "none"]
    key: str
    failure: FailureRecord | None
    text: str | None
    recalls_cut: bool = Field(default=False, exclude_if=lambda value: not value)
    """The output limit cut this answer inside its recalls, and it was used (`pr-spoken-claims.md` §3.4)."""


PartName = Literal["words", "act"]
PartEnd = Literal["accepted", "none", "refused", "failed", "dropped", "not-sent", "held"]
"""How one half of a two-part decision ended: the world accepted it; there was none (`talk: none`, `act: nothing`);
the world refused it for the last time; no usable answer came; its words went stale; it was never sent; or it waits for the end of my own line, and a later row of the log says what
became of it (`held_act.HeldActRecord`)."""


class PartRecord(CognitionModel):
    part: PartName
    request: ActionRequest | None
    """The last request built for it, whether or not it was accepted."""
    end: PartEnd
    tries: int
    """The answers that were read for it."""
    events: tuple[EventIdField, ...] = Field(default=(), exclude_if=lambda value: not value)
    """The facts its accepted request caused."""
    cause: Cause | None = Field(default=None, exclude_if=lambda value: value is None)
    """What ended it, when neither the world nor the person did."""
    unmet: str | None = Field(default=None, exclude_if=lambda value: value is None)
    """For a half that was decided and did not come about: what the next prompt says of it."""


class ConsultRecord(CognitionModel):
    outcome: ConsultOutcome
    cause: Cause | None
    attempts: tuple[AttemptRecord, ...]
    proposal: Proposal | None
    request: ActionRequest | None
    """The first accepted request."""
    stopped_by: Cause | None = Field(default=None, exclude_if=lambda value: value is None)
    """With words that are not said (`UNSAID`): what ended the consult after they were refused, when that was not the
    refusal itself. The breaker counts it as it would without them."""
    parts: tuple[PartRecord, ...] = Field(default=(), exclude_if=lambda value: not value)
    """How each half ended (`parts`), in the order they were first sent; empty for a seat without `words_with_act`."""
    refusals: tuple[str, ...] = Field(default=(), exclude_if=lambda value: not value)
    """What the world refused a two-part decision's requests with, in order: two halves of one answer can be refused, and
    its attempt keeps one failure. For any other consult the attempts hold it (`FailureRecord.note`)."""


def layer_jitter(seat: EntityKey, trigger: Trigger, layer: Layer) -> random.Random:
    """One stream per (seat, trigger, layer), reproducible and never global (§5.5.2)."""
    digest = hashlib.sha256(f"{seat}:{trigger.event}:{layer}".encode()).digest()
    return random.Random(int.from_bytes(digest[:8], "big"))


def _end(
    outcome: ConsultOutcome,
    cause: Cause | None,
    attempts: list[AttemptRecord],
    proposal: Proposal | None = None,
    request: ActionRequest | None = None,
) -> ConsultRecord:
    """The one terminal record of a consult. The engine never leaves a consult without one (AP6-2)."""
    return ConsultRecord(
        outcome=outcome,
        cause=cause,
        attempts=tuple(attempts),
        proposal=proposal,
        request=request,
    )


async def consult(input: ConsultInput, deps: ConsultDeps) -> ConsultRecord:
    return unsaid(await _decide(input, deps))


def unsaid_for(record: ConsultRecord) -> Literal["unknown_name", "leak"] | None:
    """Why a decision's words were never said, when that was a name or an identifier in them. Beside an act the world
    accepted it is the last such refusal, whatever ended the words after it, as it is for a decision without one."""
    if record.cause in UNSAID:
        return record.cause
    unsaid = any(
        part.part == "words" and part.end in ("failed", "refused", "not-sent")
        for part in record.parts
    )
    refused = _refused_words(record)
    return refused[-1] if record.outcome == "acted" and unsaid and refused else None


def _refused_words(record: ConsultRecord) -> list[Literal["unknown_name", "leak"]]:
    """Each time a decision's words were refused for a name or an identifier, in order."""
    return [
        cause
        for attempt in record.attempts
        for cause in UNSAID
        if attempt.failure is not None and attempt.failure.reason == cause
    ]


def unsaid(record: ConsultRecord) -> ConsultRecord:
    """The one rule for refused words (`pr-spoken-claims.md` §3.1): once a decision's words were refused for a name or
    an identifier, an end that would ask the fallback is `chose` instead, with the last such refusal as its cause."""
    refused = _refused_words(record)
    if not refused or record.outcome not in ("fell_back", "budget"):
        return record
    return record.model_copy(
        update={"outcome": "chose", "cause": refused[-1], "stopped_by": record.cause}
    )


async def _decide(input: ConsultInput, deps: ConsultDeps) -> ConsultRecord:
    limits = deps.limits
    jitter = {layer: layer_jitter(input.seat, input.trigger, layer) for layer in LAYERS}
    counts: dict[Layer, int] = {"transport": 0, "content": 0, "semantic": 0}
    attempts: list[AttemptRecord] = []
    calls = 0
    situation = input.situation
    feedback: Feedback = ()
    bound: dict[Layer, BoundRetry] = {
        "transport": deps.policies.transport,
        "content": deps.policies.content,
        "semantic": deps.policies.semantic,
    }

    # Wall seconds a decided line was held (`ConsultDeps.hold`): added back to the deadline.
    held_s = 0.0

    def remaining() -> float:
        return limits.expiry.remaining(deps.clock()) + held_s

    def deadline_end() -> ConsultRecord:
        """The deadline's terminal record: `stale` while no request has reached the model (#821, #822 R1), else
        `fell_back`."""
        sent = any(attempt.failure is None or not unsent(attempt.failure) for attempt in attempts)
        return _end("fell_back" if sent else "stale", "deadline", attempts)

    last_reask_spent = False

    def shown_of(current: Situation) -> Situation:
        """G-13: with the switch on, the people and person-targeted offers in a drawn order (seeded, so the same
        situation is always shown the same way); the answer is validated against this same shown situation."""
        return (
            shown_situation(input.seat, input.trigger, current) if input.shuffle_people else current
        )

    def request_for(notes: Feedback, given: ConsultInput = input) -> CompletionRequest:
        return build_request(
            given.seat,
            given.persona,
            shown_of(situation),
            given.memory,
            given.trigger,
            notes,
            attributes=given.attributes,
            fillables=given.fillables,
            answer_tokens=given.answer_tokens,
            reasons=given.reasons,
            open_choice=given.open_choice,
        )

    async def retry_or_end(layer: Layer, failure: FailureRecord) -> ConsultRecord | None:
        """The layer's decision for a failed attempt: `None` to go on, or the terminal record. After `reask_once` no
        other content re-ask follows: one content re-ask per consult is what B2 §4 allows it."""
        counts[layer] += 1
        decision = bound[layer].decide(counts[layer], failure, jitter[layer])
        if not (failure.retryable and decision.retry) or (layer == "content" and last_reask_spent):
            return _end("fell_back", layer, attempts)
        if calls >= limits.max_calls:
            return _end("fell_back", "cap", attempts)
        if decision.delay_s >= remaining():
            return deadline_end()
        await deps.sleep(decision.delay_s)
        return None

    async def reask_once(failure: FailureRecord, note: Reask) -> bool:
        """B2 §4: whether a fill's attribution failure, or a line with a word nobody may say, is re-asked. Once per consult, and
        only when no content re-ask was made before it, the content layer allows one, the call cap and the deadline
        leave room, and the ledger would admit the call (`ConsultDeps.affordable`). Otherwise the caller ends the
        consult without a call."""
        if counts["content"] > 0 or calls >= limits.max_calls:
            return False
        decision = bound["content"].decide(counts["content"] + 1, failure, jitter["content"])
        if not decision.retry or decision.delay_s >= remaining():
            return False
        if not deps.affordable(request_for((*feedback, note))):
            return False
        counts["content"] += 1
        await deps.sleep(decision.delay_s)
        return True

    while True:
        if remaining() <= 0:
            # Before the first call the trigger merely aged out (#821): `stale`, which hands nothing back.
            return deadline_end()
        if calls >= limits.max_calls:
            return _end("fell_back", "cap", attempts)
        calls += 1
        # G-13: with the switch on, the people and person-targeted offers are shown in a drawn order, and the answer is
        # validated against that same shown situation, so an offer number keeps meaning what was shown beside it.
        shown = shown_of(situation)
        request = request_for(feedback)
        key = str(cassette_key(request))
        gate = await deps.ask(request, remaining())

        if isinstance(gate, Refused):
            failure = from_gate(gate)
            attempts.append(AttemptRecord(layer="none", key=key, failure=failure, text=None))
            return _end("budget", "budget", attempts)

        if isinstance(gate, Failed):
            failure = from_gate(gate)
            attempts.append(AttemptRecord(layer="transport", key=key, failure=failure, text=None))
            ended = await retry_or_end("transport", failure)
            if ended is not None:
                return ended
            continue

        assert isinstance(gate, Completed)
        text = gate.completion.text
        if remaining() <= 0:
            # The answer came at or after the expiry: it is not acted on, whatever it says.
            attempts.append(AttemptRecord(layer="none", key=key, failure=None, text=text))
            return _end("fell_back", "deadline", attempts)
        parsed = parse_choice(
            gate.completion, fillers=bool(input.fillables), reasons=input.reasons is not None
        )
        cut = gate.completion.finish == "length" and isinstance(parsed, SocialChoice)
        attempt = partial(AttemptRecord, key=key, text=text, recalls_cut=cut)
        proposal: Proposal | ContentFailure | Unattributed
        why: str | None = None
        names_in: str | None = None
        if isinstance(parsed, SocialChoice):
            why = parsed.why
            if input.checks_names:
                # Without the re-asks that repeat a refused answer: they would make its name a known one. What the
                # world refused with was shown to the person as anything else was.
                names_in = shown_text(request_for(_world_said(feedback), input.for_names()))
            proposal = validate(
                parsed,
                shown,
                input.memory,
                input.fillables,
                heard=input.trigger.words,
                locale=input.locale,
                names_in=names_in,
                gone=input.trigger.gone(shown),
            )
        else:
            proposal = parsed
        if isinstance(proposal, Unattributed):
            failure = from_content(proposal.failure)
            failed = attempt(layer="content", failure=failure)
            note = Reask(
                kind="reask",
                previous=text,
                reason=proposal.failure.reason,
                detail=proposal.failure.detail,
            )
            if await reask_once(failure, note):
                attempts.append(failed)
                last_reask_spent = True
                feedback = (*feedback, note)
                continue
            if proposal.kept is None:
                # §5's safety rule: an unsupported or uncovered number is never spoken as remembered.
                attempts.append(failed)
                return _end("fell_back", "content", attempts)
            # §5, descriptive facts only: the words stand; the failing recalls are in `quoted`, not in `recalls`.
            proposal = proposal.kept
        if isinstance(proposal, ContentFailure):
            failure = from_content(proposal)
            attempts.append(attempt(layer="content", failure=failure))
            note = Reask(
                kind="reask", previous=text, reason=proposal.reason, detail=proposal.detail
            )
            if proposal.reason in UNSAID:
                if not await reask_once(failure, note):
                    return _end("chose", proposal.reason, attempts)
                last_reask_spent = True
                feedback = (*feedback, note)
                continue
            feedback = (*feedback, note)
            ended = await retry_or_end("content", failure)
            if ended is not None:
                return ended
            continue

        try:
            held = await deps.hold(proposal)
        except MineWorldError:
            return _end("disconnected", "disconnected", attempts, proposal=proposal)
        if held is None:
            attempts.append(attempt(layer="none", failure=None))
            return _end("dropped", "stale-hold", attempts, proposal=proposal)
        held_s += held
        newest = deps.newest()
        built = build(proposal, newest.observation)
        if built is None:
            attempts.append(attempt(layer="none", failure=None))
            return _end("chose", None, attempts, proposal=proposal)
        if isinstance(built, SemanticFailure):
            failure = from_semantic(built)
            attempts.append(attempt(layer="semantic", failure=failure))
            situation = deps.newest().situation
            feedback = (*feedback, Replan(kind="replan", rejection=built.reason))
            ended = await retry_or_end("semantic", failure)
            if ended is not None:
                return ended
            continue

        if input.reasons is not None:
            deps.sending(input.sending(built, proposal, why, names_in))
        while True:
            if not deps.current():
                attempts.append(attempt(layer="none", failure=None))
                return _end("dropped", None, attempts, proposal=proposal)
            try:
                answer = EXPIRED if remaining() <= 0 else await deps.submit(built)
            except MineWorldError:
                return _end("disconnected", "disconnected", attempts, proposal=proposal)
            if isinstance(answer, Expired):
                attempts.append(attempt(layer="none", failure=None))
                return _end("fell_back", "deadline", attempts, proposal=proposal)
            if not (isinstance(answer, RefusedRequest) and answer.code == RATE_LIMITED):
                break
            # The seat's request budget is spent (S27-a): wait as the transport layer says, at least
            # `retry_after_ms`, and send the same request again. No model call, so the call cap does not
            # apply; running out ends like any frame refusal, which the breaker does not count (D-P6b-35).
            failure = from_refused(answer)
            attempts.append(attempt(layer="transport", failure=failure))
            counts["transport"] += 1
            decision = bound["transport"].decide(counts["transport"], failure, jitter["transport"])
            if not decision.retry or decision.delay_s >= remaining():
                return _end("fell_back", "frame", attempts, proposal=proposal)
            await deps.sleep(decision.delay_s)
        if isinstance(answer, RefusedRequest):
            attempts.append(attempt(layer="none", failure=from_refused(answer)))
            return _end("fell_back", "frame", attempts, proposal=proposal)
        if isinstance(answer.result, Accepted):
            attempts.append(attempt(layer="none", failure=None))
            return _end("acted", None, attempts, proposal=proposal, request=built)
        reason = "unavailable" if answer.result == "unavailable" else "rejected"
        note = deps.refusal(answer)
        failure = from_semantic(
            SemanticFailure(reason=reason, detail="the world refused the request"), note
        )
        attempts.append(attempt(layer="semantic", failure=failure))
        situation = deps.newest().situation
        feedback = (*feedback, Replan(kind="replan", rejection=note))
        ended = await retry_or_end("semantic", failure)
        if ended is not None:
            return ended


def refusal_note(answer: Answered, reader: Callable[[Wording], str] | None) -> str:
    """What the re-ask note says the world refused with (§4.6 of the FR-1 design, N3): the resolving pack's wording
    when it words the refusal, read with the seat's names; else the wire's own code — a pack's `code` for a system
    rejection, the kernel kind's snake-case name otherwise; `unavailable` when no pack provides the act. Never the
    developer `detail`. Interface: the same offers are listed again, and nothing is remembered."""
    if answer.wording is not None and reader is not None:
        return reader(answer.wording)
    result = answer.result
    if not isinstance(result, Rejected):
        return "unavailable"
    rejection = result.rejected
    return rejection.system.code if isinstance(rejection, SystemRejection) else rejection


def _world_said(notes: Feedback) -> Feedback:
    return tuple(note for note in notes if note.kind == "replan")


def shown_text(request: CompletionRequest) -> str:
    """Everything a request shows the person: what the name check knows."""
    return "\n".join(message.text for message in request.messages)


STALE_STREAK = 3
"""Consecutive `stale` consults after which the runner hands the seat back (operator, 2026-12-12): a runner too slow
to reach the model in time must not leave its Person inert behind a held seat."""


def unsent(failure: FailureRecord) -> bool:
    """Whether a failed attempt sent nothing to the model: refused by the budget, or cut in the slot queue."""
    return failure.cls == "budget" or failure.reason == "queue_timeout"


def stale_streak_record(stale: ConsultRecord) -> ConsultRecord:
    """The decision the runner logs when the `STALE_STREAK`-th consecutive consult is `stale`: a handback, cause
    `stale-streak`, with that consult's attempts. The breaker does not count it (`breaker_outcome`)."""
    return _end("fell_back", "stale-streak", list(stale.attempts))


def breaker_outcome(record: ConsultRecord) -> BreakerOutcome | None:
    """What the breaker counts from a consult (§5.6): `None` for the outcomes the model is not at fault for."""
    if record.stopped_by is not None:
        return None if record.stopped_by in ("budget", "frame") else "failure"
    if record.outcome in ("acted", "chose"):
        return "success"
    if record.outcome in ("budget", "disconnected", "dropped", "stale"):
        return None
    if record.cause in ("frame", "stale-streak"):
        return None
    return "failure"

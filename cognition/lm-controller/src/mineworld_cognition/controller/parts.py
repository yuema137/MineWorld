"""One decision that may hold words and an act: two ordinary requests, each settled alone (D-DA-1, `ARC-402`).

`consult_parts` is `consult` for a seat with `words_with_act`. The rule everything follows from: **each half stands alone.**

```text
order     words, then the act. An act does not wait for a line to end, nor for words that are asked again: it goes at once
waits     an act of the kinds `acts_after_words`, whatever form it was chosen in, goes once the words are settled: said,
          refused for the last time, dropped or not sent. It is never lost because of them, and needs no model call to go
held      an act, whatever its kind, that was open when the person decided and that the world answers with `busy` while
          the line just said goes on is not asked for again: the host sends it once the line is over (`held_act`)
again     only a half that came back is asked for again, within the seat's retry settings, counted per half
stale     words are dropped when the line they answer went stale or its speaker has said something newer; the act stands
ends      an accepted half makes the consult `acted`, whatever became of the other, so nobody acts for this person
```

A half that was decided and did not come about is told to the person once, in the next prompt (`unmet_after`): what they
remember is only what happened. `ConsultRecord.parts` says how each half ended. The order of its rows is the order the halves were first sent in, which a
replay follows.
"""

from __future__ import annotations

from collections.abc import Sequence
from dataclasses import dataclass, field
from typing import Literal

from mineworld_sdk.errors import MineWorldError
from mineworld_sdk.session import RefusedRequest
from mineworld_sdk.wire.contract import (
    Accepted,
    ActionRequest,
    Affordance,
    Observation,
    Rejected,
)
from mineworld_sdk.wire.ids import ActionTypeId, EventId

from mineworld_cognition.backend.canonical import cassette_key
from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.controller.choice import ContentFailure
from mineworld_cognition.controller.consult import (
    LAYERS,
    UNSAID,
    AttemptRecord,
    Cause,
    ConsultDeps,
    ConsultInput,
    ConsultOutcome,
    ConsultRecord,
    Layer,
    PartEnd,
    PartName,
    PartRecord,
    consult,
    layer_jitter,
    shown_text,
    unsaid,
    unsent,
)
from mineworld_cognition.controller.deadline import EXPIRED, Expired
from mineworld_cognition.controller.failures import (
    RATE_LIMITED,
    FailureRecord,
    from_content,
    from_gate,
    from_refused,
    from_semantic,
)
from mineworld_cognition.controller.held_act import TOO_LATE, HeldAct, not_done, whereabouts
from mineworld_cognition.controller.intent import SLEEP, WALK_TO, SemanticFailure, build
from mineworld_cognition.controller.parts_choice import (
    Judged,
    PartsChoice,
    judged,
    parse_parts,
)
from mineworld_cognition.controller.parts_prompt import PartsNote, parts_request
from mineworld_cognition.controller.prompt import offer_text, shown_situation, unusable
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.controller.validate import (
    Attempt,
    Fill,
    Go,
    Proposal,
    Sleep,
    Unattributed,
)
from mineworld_cognition.gateway import Failed, ModelUnavailable, Refused

NOUN: dict[PartName, str] = {"words": "What I said", "act": "What I chose to do"}
REASONS: dict[Cause, str] = {
    "unknown_name": "it named nobody I know of",
    "leak": "it was not in words that people use",
    "content": "it did not come out right",
}
"""Why a half did not come about, where the world gave no reason. It never repeats the words: a name nobody bears would be
known from then on."""
BUSY = "busy"
"""What the world answers when the person, or what they turn to, is taken up just now."""


@dataclass
class _Half:
    """One half of the decision. `open`: the model is asked for it, and `proposal` is set once its answer may be sent.
    `waiting`: decided, and sent once the words are settled. `closed`: it ended, as `end` says."""

    part: PartName
    state: Literal["open", "waiting", "closed"] = "open"
    end: PartEnd = "not-sent"
    cause: Cause | None = None
    tries: int = 0
    proposal: Proposal | None = None
    offered: Affordance | None = None
    """The offer an `attempt` chose: found again by what it is, since its place in the list may have changed."""
    request: ActionRequest | None = None
    """What the last answer for it made it send; a half that is not sent has none."""
    events: tuple[EventId, ...] = ()
    counts: dict[Layer, int] = field(default_factory=lambda: dict.fromkeys(LAYERS, 0))
    why: str | None = None
    """Why the person does it, as the last answer for it said (D-DA-2). A re-ask of the words alone leaves it."""
    wanted: str | None = None
    """That what the last readable answer decided did not come about, as the person would say it; `None` when it decided
    nothing."""
    decided_at: int = 0
    """The world second of the situation that answer was given in."""
    note: str | None = None
    """Why that did not come about: what the world said, or what stood in the way."""
    last_reask_spent: bool = False
    """Its one re-ask for an attribution or for a word nobody may say was made (`_Parts._reask_once`)."""

    @property
    def ready(self) -> bool:
        return self.state == "open" and self.proposal is not None

    def close(self, end: PartEnd, cause: Cause | None = None) -> None:
        self.state, self.end, self.cause = "closed", end, cause

    @property
    def reason(self) -> str:
        """Why it did not come about, plainly."""
        if self.end == "dropped" and self.cause is None:
            return "they had said something else by then"
        if self.note is not None and self.end != "dropped":
            return self.note.rstrip(".")
        return REASONS.get(self.cause, TOO_LATE) if self.cause is not None else TOO_LATE

    @property
    def unmet(self) -> str | None:
        """What the next prompt says of a half that was decided and did not come about. A held act may still."""
        if self.wanted is None or self.end in ("accepted", "none", "held"):
            return None
        return not_done(self.decided_at, self.wanted, self.reason)


async def decide(input: ConsultInput, deps: ConsultDeps) -> ConsultRecord:
    """One consult in the form the seat is configured for: one act an answer, or words and an act."""
    return await (consult_parts if input.words_with_act else consult)(input, deps)


async def consult_parts(input: ConsultInput, deps: ConsultDeps) -> ConsultRecord:
    return unsaid(await _Parts(input, deps).run())


def was_answered(record: ConsultRecord) -> bool:
    """Whether a model answered during the consult, so that what its prompt said has been told."""
    return any(attempt.text is not None for attempt in record.attempts)


def unmet_after(before: tuple[str, ...], record: ConsultRecord) -> tuple[str, ...]:
    """What the prompt after `record` says did not happen. `before`, what this decision's own prompt said, is done with
    once a model has answered it."""
    return (
        *(() if was_answered(record) else before),
        *(part.unmet for part in record.parts if part.unmet is not None),
    )


class _Parts:
    def __init__(self, input: ConsultInput, deps: ConsultDeps) -> None:
        self._input = input
        self._deps = deps
        self._words = _Half("words")
        self._act = _Half("act")
        self._aloud = False
        """The last answer for the words half had words in it: a farewell without them holds nothing back."""
        self._jitter = {layer: layer_jitter(input.seat, input.trigger, layer) for layer in LAYERS}
        self._attempts: list[AttemptRecord] = []
        self._refusals: list[str] = []
        """What the world refused a request with, in order: shown to the person, so a name in it is a known one."""
        self._shown = self._situation = input.situation
        self._decided_on: Observation | None = None
        """The observation of the last question: what was open as the person decided."""
        self._notes: tuple[PartsNote, ...] = ()
        self._calls = 0
        self._transport = 0
        self._held_s = 0.0
        self._sent: list[_Half] = []
        self._accepted: ActionRequest | None = None
        """The first request the world accepted."""
        self._text = ""
        self._recalls_cut = False
        """The answer in hand was cut inside its recalls, and used."""
        # What came of the answer in hand: why a half came back, the first failure, the longest wait before asking.
        self._why: list[str] = []
        self._failure: FailureRecord | None = None
        self._delay = 0.0

    # ── The loop ──────────────────────────────────────────────────────────────────────────────────

    async def run(self) -> ConsultRecord:
        words, act = self._words, self._act
        while words.state != "closed" or act.state != "closed":
            self._why, self._failure, self._delay = [], None, 0.0
            if act.state == "waiting" and words.state == "closed":
                # It needs no model call, so it goes even past the deadline.
                await self._send(act, late=True)
            elif words.state == "open" and act.tries and self._stale():
                words.close("dropped")
                continue
            else:
                await self._ask()
            if self._why and (words.state == "open" or act.state == "open"):
                happened = (*_so_far(words, act, self._aloud), *self._why)
                self._notes = (*self._notes, PartsNote(previous=self._text, happened=happened))
                self._situation = self._deps.newest().situation
                await self._deps.sleep(self._delay)
        return self._record()

    async def _ask(self) -> None:
        """One model call for the open halves, and what comes of its answer."""
        if self._remaining() <= 0:
            return self._stop("deadline")
        if self._calls >= self._deps.limits.max_calls:
            return self._stop("cap")
        self._calls += 1
        situation = self._situation
        self._shown = (
            shown_situation(self._input.seat, self._input.trigger, situation)
            if self._input.shuffle_people
            else situation
        )
        self._decided_on = self._deps.newest().observation
        offers = self._decided_on.affordances
        request = self._request(self._notes)
        key = str(cassette_key(request))
        try:
            gate = await self._deps.ask(request, self._remaining())
        except ModelUnavailable:
            # A lockstep run stops on an unavailable model, and steps this instant again when it resumes. After an
            # accepted half that would do it twice, so the decision ends here; the next consult stops the run.
            if self._accepted is None:
                raise
            return self._stop("transport")
        if isinstance(gate, Refused):
            self._attempt("none", key, from_gate(gate), None)
            return self._stop("budget")
        if isinstance(gate, Failed):
            return await self._failed_call(key, from_gate(gate))
        self._text = gate.completion.text
        if self._remaining() <= 0:
            # The answer came at or after the expiry: it is not acted on, whatever it says.
            self._attempt("none", key, None, self._text)
            return self._stop("deadline")
        self._read(gate.completion, offers)
        await self._dispatch()
        failure = self._failure
        cls = "none" if failure is None else failure.cls
        self._attempt(cls if cls in ("content", "semantic") else "none", key, failure, self._text)

    def _read(self, completion: Completion, offers: Sequence[Affordance]) -> None:
        """The answer, half by half: `proposal` where it may be sent."""
        words, act = self._words, self._act
        asked = [half for half in (words, act) if half.state == "open"]
        choice = parse_parts(
            completion,
            words=words in asked,
            act=act in asked,
            reasons=self._input.reasons is not None,
        )
        for half in asked:
            half.tries += 1
            half.proposal = half.request = None
        if isinstance(choice, ContentFailure):
            why = unusable("That answer", choice.reason, choice.detail)
            for half in asked:
                self._came_back(half, "content", from_content(choice), why)
            return
        self._recalls_cut = completion.finish == "length"
        for half in asked:
            half.note, half.wanted = None, _wanted(half.part, choice, self._shown)
            half.decided_at = self._shown.at
        if act in asked:
            act.why = choice.why
        if words in asked:
            self._aloud = choice.talk in ("say", "end") and choice.words != ""
        for half, verdict in zip((words, act), self._judged(choice), strict=True):
            if half in asked:
                half.proposal = self._settled(half, verdict)
        if isinstance(act.proposal, Attempt) and act in asked:
            act.offered = offers[act.proposal.offer.position]

    async def _dispatch(self) -> None:
        """Sends what the answer decided, in the order of D-DA-1's table."""
        words, act = self._words, self._act
        moves = act.ready and _action_type(act) in self._input.acts_after_words
        if act.ready:
            self._deps.begun()
        speaks = words.proposal if words.ready else None
        if act.ready and not moves and (speaks is None or self._deps.must_wait(speaks)):
            await self._send(act)
        if words.ready:
            await self._speak(words)
        if act.ready and moves and self._aloud and words.state == "open":
            act.state = "waiting"
        elif act.ready:
            await self._send(act, late=moves and self._aloud)

    # ── One request ───────────────────────────────────────────────────────────────────────────────

    async def _speak(self, words: _Half) -> None:
        """Holds the words until they may be said (CC-d §4.4), then says them; stale ones are dropped."""
        assert words.proposal is not None
        try:
            held = await self._deps.hold(words.proposal)
        except MineWorldError:
            return self._lost()
        if held is None:
            return words.close("dropped", "stale-hold")
        self._held_s += held
        await self._send(words)

    async def _send(self, half: _Half, *, late: bool = False) -> None:
        """One request, its answer, and what it makes of `half`. `late`: whatever the deadline says."""
        # Asked before the request is built, whose failure would hide the reason, and again after each wait.
        if self._too_late(half):
            return half.close("dropped")
        built = self._built(half)
        if isinstance(built, SemanticFailure):
            taken_up = self._taken_up(half)
            if taken_up is not None and await self._waits(half, taken_up):
                return
            half.note = built.detail
            why = f"{NOUN[half.part]} could not be done: {built.detail}."
            return self._came_back(half, "semantic", from_semantic(built), why, "not-sent")
        half.request = built
        if self._input.reasons is not None:
            assert half.proposal is not None, "only a decided half is sent"
            shown = self._names_in()
            self._deps.sending(self._input.sending(built, half.proposal, half.why, shown))
        if half not in self._sent:
            self._sent.append(half)
        while True:
            try:
                if late:
                    answer = await self._deps.settle(built)
                else:
                    answer = EXPIRED if self._remaining() <= 0 else await self._deps.submit(built)
            except MineWorldError:
                return self._lost()
            if isinstance(answer, Expired):
                return half.close("not-sent", "deadline")
            if not isinstance(answer, RefusedRequest):
                break
            if answer.code != RATE_LIMITED or not await self._waited(from_refused(answer), late):
                return half.close("not-sent", "frame")
            if self._too_late(half):
                return half.close("dropped")
        if isinstance(answer.result, Accepted):
            half.close("accepted")
            half.events = tuple(answer.result.accepted.events)
            self._accepted = self._accepted or built
            return
        reason = "unavailable" if answer.result == "unavailable" else "rejected"
        refused = SemanticFailure(reason=reason, detail="the world refused the request")
        note = self._deps.refusal(answer)
        self._refusals.append(note)
        half.note = note
        busy = isinstance(answer.result, Rejected) and answer.result.rejected == BUSY
        if busy and await self._waits(half, built):
            return
        why = f"{NOUN[half.part]} was refused: {note}."
        self._came_back(half, "semantic", from_semantic(refused, note), why, "refused")

    def _taken_up(self, half: _Half) -> ActionRequest | None:
        """The request of an act that was open when the person decided and that the newest offers call `busy`: the answer
        the world would give, come before the question."""
        if half is not self._act or half.proposal is None or self._decided_on is None:
            return None
        request = build(half.proposal, self._decided_on)
        if not isinstance(request, ActionRequest):
            return None
        same = (request.action_type, request.target)
        now = [
            offer
            for offer in self._deps.newest().observation.affordances
            if (offer.action_type, offer.target) == same
        ]
        busy = bool(now) and all(offer.unavailable_reason == BUSY for offer in now)
        return request if busy else None

    async def _waits(self, half: _Half, request: ActionRequest) -> bool:
        """Whether `request`, called busy, is held until the line this decision said is over (`held_act`)."""
        if half is not self._act or not self._speaking():
            return False
        until = await self._deps.line_ends(self._words.events)
        if until is None or until <= self._deps.newest().observation.at:
            return False
        assert half.proposal is not None and half.wanted is not None, "only a decided half is sent"
        assert self._decided_on is not None, "an act is decided in answer to a question"
        reason = None
        if self._input.reasons is not None:
            shown = self._names_in()
            reason = self._input.sending(request, half.proposal, half.why, shown)
        self._deps.hold_act(
            HeldAct(
                request=request,
                as_offered=isinstance(half.proposal, Attempt) and half.proposal.amount is None,
                until=until,
                place=whereabouts(self._decided_on),
                decided_at=half.decided_at,
                wanted=half.wanted,
                why=None if reason is None else reason.why,
                invented=reason is not None and reason.invented,
                recalls=() if reason is None else reason.recalls,
            )
        )
        half.request = request
        if half not in self._sent:
            self._sent.append(half)
        half.close("held")
        return True

    def _too_late(self, half: _Half) -> bool:
        """Whether these are words, and the person they answer has said something else since."""
        return half is self._words and not self._deps.current()

    def _built(self, half: _Half) -> ActionRequest | SemanticFailure:
        observation = self._deps.newest().observation
        proposal = half.proposal
        assert proposal is not None, "only a decided half is sent"
        if isinstance(proposal, Attempt) and half.offered is not None:
            position = _where(half.offered, observation.affordances)
            if position is None:
                return SemanticFailure(reason="not_offered", detail="it is no longer offered")
            offer = proposal.offer.model_copy(update={"position": position})
            proposal = proposal.model_copy(update={"offer": offer})
        built = build(proposal, observation)
        assert built is not None, "`none` and `nothing` are closed, never sent"
        return built

    async def _waited(self, failure: FailureRecord, late: bool) -> bool:
        """Whether the seat's request rate was waited for, so that the same request goes again (D-P6b-35)."""
        self._transport += 1
        decision = self._deps.policies.transport.decide(
            self._transport, failure, self._jitter["transport"]
        )
        if not decision.retry or (not late and decision.delay_s >= self._remaining()):
            return False
        await self._deps.sleep(decision.delay_s)
        return True

    # ── A half that comes back, or ends ───────────────────────────────────────────────────────────

    def _names_in(self) -> str | None:
        """What the name check knows: what was shown, without the notes, which can repeat a refused answer; with what the
        world refused, as `consult` has it."""
        if not self._input.checks_names:
            return None
        return "\n".join((shown_text(self._request((), self._input.for_names())), *self._refusals))

    def _judged(self, choice: PartsChoice) -> tuple[Judged | None, Judged | None]:
        return judged(
            choice,
            self._shown,
            self._input.memory,
            self._input.fillables,
            heard=self._input.trigger.words,
            locale=self._input.locale,
            names_in=self._names_in(),
            gone=self._input.trigger.gone(self._shown),
        )

    def _settled(self, half: _Half, verdict: Judged | None) -> Proposal | None:
        """The half's proposal when it may be sent; otherwise the half ended, or will be asked for again."""
        if verdict is None:
            half.close("none")
            return None
        if isinstance(verdict, Unattributed):
            if self._reask_once(half, verdict.failure):
                return None
            if verdict.kept is None:
                self._failure = self._failure or from_content(verdict.failure)
                half.close("failed", "content")
                return None
            return verdict.kept  # B2 §5: descriptive facts only, so the words stand
        if isinstance(verdict, ContentFailure) and verdict.reason in UNSAID:
            half.note = REASONS[verdict.reason]
            if not self._reask_once(half, verdict):
                self._failure = self._failure or from_content(verdict)
                half.close("failed", verdict.reason)
            return None
        if isinstance(verdict, ContentFailure):
            self._came_back(half, "content", from_content(verdict), _unusable(half, verdict))
            return None
        return verdict

    def _reask_once(self, half: _Half, failure: ContentFailure) -> bool:
        """B2 §4 and `pr-spoken-claims.md` §3.1: one re-ask a half for a fill's attribution, or for a word nobody may
        say, only when no content re-ask was made for it before and the call cap, the deadline and the ledger leave
        room."""
        record, why = from_content(failure), _unusable(half, failure)
        if half.counts["content"] or self._calls >= self._deps.limits.max_calls:
            return False
        decision = self._deps.policies.content.decide(1, record, self._jitter["content"])
        if not decision.retry or decision.delay_s >= self._remaining():
            return False
        note = PartsNote(previous=self._text, happened=(why,))
        if not self._deps.affordable(self._request((*self._notes, note))):
            return False
        half.counts["content"] += 1
        half.last_reask_spent = True
        self._again(record, why, decision.delay_s)
        return True

    def _came_back(
        self,
        half: _Half,
        layer: Literal["content", "semantic"],
        failure: FailureRecord,
        why: str,
        end: PartEnd = "failed",
    ) -> None:
        """`half` could not be sent, or the world refused it: it is asked for again, or ends as `end`."""
        half.counts[layer] += 1
        policy = self._deps.policies.content if layer == "content" else self._deps.policies.semantic
        decision = policy.decide(half.counts[layer], failure, self._jitter[layer])
        self._failure = self._failure or failure
        if not decision.retry or (layer == "content" and half.last_reask_spent):
            half.close(end, layer)
        elif self._calls >= self._deps.limits.max_calls:
            half.close(end, "cap")
        elif decision.delay_s >= self._remaining():
            half.close(end, "deadline")
        else:
            half.state, half.proposal = "open", None
            self._again(failure, why, decision.delay_s)

    def _again(self, failure: FailureRecord, why: str, delay_s: float) -> None:
        self._failure = self._failure or failure
        self._delay = max(self._delay, delay_s)
        if why not in self._why:
            self._why.append(why)

    async def _failed_call(self, key: str, failure: FailureRecord) -> None:
        self._attempt("transport", key, failure, None)
        self._transport += 1
        decision = self._deps.policies.transport.decide(
            self._transport, failure, self._jitter["transport"]
        )
        if not (failure.retryable and decision.retry):
            self._stop("transport")
        elif self._calls >= self._deps.limits.max_calls:
            self._stop("cap")
        elif decision.delay_s >= self._remaining():
            self._stop("deadline")
        else:
            await self._deps.sleep(decision.delay_s)

    def _stop(self, cause: Cause) -> None:
        """No further model call: the open halves end. An act that waits still goes (`run`)."""
        for half in (self._words, self._act):
            if half.state == "open":
                half.close("not-sent", cause)

    def _lost(self) -> None:
        """The connection is gone: nothing more can be sent, an act that waits included."""
        for half in (self._words, self._act):
            if half.state != "closed":
                half.close("not-sent", "disconnected")

    # ── Small readings ────────────────────────────────────────────────────────────────────────────

    def _remaining(self) -> float:
        return self._deps.limits.expiry.remaining(self._deps.clock()) + self._held_s

    def _stale(self) -> bool:
        """The person I would answer has said something newer: words are not asked for again."""
        return self._act.state != "open" and not self._deps.current()

    def _speaking(self) -> bool:
        return self._words.end == "accepted" and self._aloud

    def _request(
        self, notes: tuple[PartsNote, ...], given: ConsultInput | None = None
    ) -> CompletionRequest:
        given = given or self._input
        return parts_request(
            given.seat,
            given.persona,
            self._shown,
            given.memory,
            given.trigger,
            notes,
            words=self._words.state == "open",
            act=self._act.state == "open",
            attributes=given.attributes,
            fillables=given.fillables,
            answer_tokens=given.answer_tokens,
            unmet=given.unmet,
            reasons=given.reasons,
            open_choice=given.open_choice,
        )

    def _attempt(
        self,
        layer: Literal["transport", "content", "semantic", "none"],
        key: str,
        failure: FailureRecord | None,
        text: str | None,
    ) -> None:
        self._attempts.append(
            AttemptRecord(
                layer=layer, key=key, failure=failure, text=text, recalls_cut=self._recalls_cut
            )
        )
        self._recalls_cut = False

    def _record(self) -> ConsultRecord:
        words, act = self._words, self._act
        reached = any(a.failure is None or not unsent(a.failure) for a in self._attempts)
        outcome, cause = ended(words, act, reached=reached)
        shown = words if words.end == "accepted" or act.proposal is None else act
        rest = [half for half in (words, act) if half not in self._sent]
        return ConsultRecord(
            outcome=outcome,
            cause=cause,
            attempts=tuple(self._attempts),
            proposal=shown.proposal,
            request=self._accepted,
            parts=tuple(
                PartRecord(
                    part=half.part,
                    request=half.request,
                    end=half.end,
                    tries=half.tries,
                    events=half.events,
                    cause=half.cause,
                    unmet=half.unmet,
                )
                for half in (*self._sent, *rest)
                if half.tries
            ),
            refusals=tuple(self._refusals),
        )


def ended(words: _Half, act: _Half, *, reached: bool) -> tuple[ConsultOutcome, Cause | None]:
    """The outcome table of D-DA-1. `reached`: some request was sent to the model (else a deadline is `stale`)."""
    if "accepted" in (words.end, act.end):
        return "acted", None
    if words.end == act.end == "none":
        return "chose", None
    if act.end == "none" and words.cause in UNSAID:
        return "chose", words.cause
    if act.end == "none" and words.end == "dropped":
        return "dropped", words.cause
    # Words that are never said leave what stopped the act; `consult.unsaid` then keeps the fallback out of it.
    cause = (act if words.end in ("none", "dropped") or words.cause in UNSAID else words).cause
    if cause == "budget" or cause == "disconnected":
        return cause, cause
    if cause == "deadline" and not reached:
        return "stale", cause
    return "fell_back", cause


def _so_far(words: _Half, act: _Half, aloud: bool) -> tuple[str, ...]:
    """What already became of the decision, plainly."""
    lines: list[str] = []
    if words.state == "closed" and words.end != "none":
        said = "I said that." if aloud else "I took my leave."
        lines.append(said if words.end == "accepted" else "I did not say that.")
    if act.state == "waiting":
        lines.append("What I chose to do waits until my words are settled.")
    elif act.state == "closed" and act.end != "none":
        did = "is done" if act.end == "accepted" else f"did not happen: {act.reason}"
        lines.append(f"{NOUN['act']} {did}.")
    return tuple(lines)


def _wanted(part: PartName, choice: PartsChoice, shown: Situation) -> str | None:
    """That what the answer decided for `part` did not come about, in the names the person was shown."""
    if part == "words":
        if choice.talk in (None, "none"):
            return None
        known = (*shown.talk_to, *shown.talk_after, *shown.end_with)
        named = shown.person_called(choice.to)
        them = named if named in known else None
        if choice.talk == "end" and not choice.words:
            return "My taking leave" + (f" of {them}" if them else "") + " did not happen"
        return "What I wanted to say" + (f" to {them}" if them else "") + " was not said"
    if choice.act in (None, "nothing"):
        return None
    what = None
    if choice.act == "attempt":
        what = next((offer_text(o) for o in shown.offers if o.number == choice.offer), None)
    elif choice.act == "go" and (place := shown.place_called(choice.place)) is not None:
        what = f"walk to {place.label}"
    elif choice.act == "sleep":
        what = "sleep"
    return NOUN["act"] + ("" if what is None else f' ("{what}")') + " did not happen"


def _unusable(half: _Half, failure: ContentFailure) -> str:
    return unusable(NOUN[half.part], failure.reason, failure.detail)


def _action_type(half: _Half) -> ActionTypeId | None:
    """The type of the request the half would send, whatever form it was chosen in."""
    proposal = half.proposal
    if isinstance(proposal, Go):
        return WALK_TO
    if isinstance(proposal, Sleep):
        return SLEEP
    if isinstance(proposal, Attempt):
        return proposal.offer.action_type
    return proposal.action_type if isinstance(proposal, Fill) else None


def _where(offered: Affordance, now: Sequence[Affordance]) -> int | None:
    """Where the offer stands now, matched by its type, target and payload."""
    for position, affordance in enumerate(now):
        if (affordance.action_type, affordance.target, affordance.payload) == (
            offered.action_type,
            offered.target,
            offered.payload,
        ):
            return position
    return None

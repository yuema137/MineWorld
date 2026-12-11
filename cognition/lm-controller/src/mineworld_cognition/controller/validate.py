"""`validate`: a parsed choice becomes a proposal, or a typed content failure (pr-s10-p6 §5.2.6, C6).

Every rule is one row of the table in §5.2.6, applied in order for the chosen `act`. Fields that do not belong to
the chosen act are ignored, not refused. A proposal names people and offers by id and position, never by label.
A recall is `{"quote": "<words>"}` (DM-20261128-4 A2', operator 2026-11-29, replacing A2's `{"memory": N}`): any
other shape is `malformed_recall`, never repaired. The controller resolves the quote to the one citable shown line
whose words contain it and keeps that line's token (`[#N]` or `[#A-B]`); a quote that matches no line or several is
rejected and left out. `forged_recall` is no longer raised; the reason stays so that older decision logs parse.
"""

from __future__ import annotations

import re
from typing import Literal

from mineworld_sdk.wire.ids import ActionTypeId, EntityId, JsonValue
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.choice import WORDS_MAX_CHARS, ContentFailure, SocialChoice
from mineworld_cognition.controller.fill.base import Fillable
from mineworld_cognition.controller.situation import Offer, Situation
from mineworld_cognition.memory.retrieve import MemorySection

CITATION = re.compile(r"\[#[^\]]*\]")
DELIMITERS = ("<<<", ">>>")
WORDS_MAX_BYTES = 480

QuoteOutcome = Literal["resolved", "no_line", "ambiguous", "own_line", "traced"]
"""`own_line` (§11.17): the quote is held only by a record of my own act or words, and its recorded citations lead
to no other person's shown line. `traced` (§11.20): held by one line of mine whose recorded citations led back to
other people's shown lines (`sources`)."""


def _empty(value: tuple[str, ...]) -> bool:
    return not value


class Quoted(CognitionModel):
    """One recall the model claimed (DM-20261128-4 A2'): its quote, and the token it resolved to, if any; for a
    traced quote (§11.20), the tokens visited (`chain`, starting at my own line) and the sources reached."""

    quote: str
    resolved: str | None
    outcome: QuoteOutcome
    chain: tuple[str, ...] = Field(default=(), exclude_if=_empty)
    sources: tuple[str, ...] = Field(default=(), exclude_if=_empty)


def _no_quotes(value: tuple[Quoted, ...]) -> bool:
    """`quoted` is left out of a logged record when empty, so a record without quotes is written as before."""
    return not value


class Say(CognitionModel):
    kind: Literal["say"]
    to: EntityId
    words: str
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""


class Attempt(CognitionModel):
    kind: Literal["attempt"]
    offer: Offer
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""
    amount: int | None = None
    """The amount chosen for an offer with an `up_to`; `None` takes the offer as it stands."""


class Go(CognitionModel):
    """Set out for a listed place (`pr-le-leave-early.md` §0.4 item 3): one `walk-to`, then the pacer."""

    kind: Literal["go"]
    place: EntityId
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""


class Sleep(CognitionModel):
    """Lie down to sleep here, for `minutes` (S35 N-e). The world decides whether that length is allowed here."""

    kind: Literal["sleep"]
    minutes: int
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""


class End(CognitionModel):
    """Take leave of a conversation partner (pr-conversation-closings G1): one `end-conversation`, with `words` as
    the last line, or none when empty. The world decides whether the farewell, and its words, are allowed."""

    kind: Literal["end"]
    to: EntityId
    words: str
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""


class Nothing(CognitionModel):
    kind: Literal["nothing"]
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""


class Fill(CognitionModel):
    """An incomplete offer filled (S31-d §5.8; `ARC-183`): the payload a listed filler built from checked, typed
    fields. Never text the model wrote as a payload."""

    kind: Literal["fill"]
    action_type: ActionTypeId
    target: EntityId | None
    payload: JsonValue
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""


Proposal = Say | Attempt | End | Go | Sleep | Fill | Nothing
"""What the model proposed, validated. The only shapes a request may be built from (`ARC-72`, `INV-10`)."""


def validate(
    choice: SocialChoice,
    situation: Situation,
    memory: MemorySection,
    fillables: tuple[Fillable, ...] = (),
) -> Proposal | ContentFailure:
    """Applies §5.2.6's rules to one parsed answer, in table order for the chosen act. `fill` is checked by the
    listed filler it names (`fillables`); with none listed the parser has already refused it."""
    if choice.act == "fill":
        proposal = _fill(choice, fillables)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "say":
        proposal = _say(choice, situation)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "attempt":
        proposal = _attempt(choice, situation)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "end":
        proposal = _end(choice, situation)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "go":
        proposal = _go(choice, situation)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "sleep":
        proposal = _sleep(choice, situation)
        if isinstance(proposal, ContentFailure):
            return proposal
    else:
        proposal = Nothing(kind="nothing", recalls=())
    recalls = _recalls(choice.recalls, memory)
    if isinstance(recalls, ContentFailure):
        return recalls
    return _with_recalls(proposal, recalls)


def _say(choice: SocialChoice, situation: Situation) -> Say | ContentFailure:
    label = choice.to
    if label is None or label not in situation.talk_to:
        return ContentFailure(reason="unknown_person", detail="the person is not one I can talk to")
    entity = next((person.entity for person in situation.present if person.label == label), None)
    if entity is None:
        return ContentFailure(reason="unknown_person", detail="the person is not here")
    if choice.words == "":
        return ContentFailure(reason="empty_words", detail="there is nothing to say")
    refused = _words_refused(choice.words)
    if refused is not None:
        return refused
    return Say(kind="say", to=entity, words=choice.words, recalls=())


def _end(choice: SocialChoice, situation: Situation) -> End | ContentFailure:
    """`end` names a person conversation offers me `end-conversation` with; its words may be empty (a wordless
    farewell), and otherwise are checked as `say`'s are."""
    if not situation.end_with:
        return ContentFailure(
            reason="unknown_offer", detail="ending a conversation is not offered now"
        )
    label = choice.to
    if label is None or label not in situation.end_with:
        return ContentFailure(reason="unknown_person", detail="I am not talking with that person")
    entity = next((person.entity for person in situation.present if person.label == label), None)
    if entity is None:
        return ContentFailure(reason="unknown_person", detail="the person is not here")
    refused = None if choice.words == "" else _words_refused(choice.words)
    if refused is not None:
        return refused
    return End(kind="end", to=entity, words=choice.words, recalls=())


def _words_refused(words: str) -> ContentFailure | None:
    if len(words.encode("utf-8")) > WORDS_MAX_BYTES or len(words) > WORDS_MAX_CHARS:
        return ContentFailure(reason="words_too_long", detail="the words exceed 480 bytes")
    if any(token in words for token in DELIMITERS) or CITATION.search(words):
        return ContentFailure(reason="leak", detail="the words contain a control token")
    return None


def _attempt(choice: SocialChoice, situation: Situation) -> Attempt | ContentFailure:
    for offer in situation.offers:
        if offer.number != choice.offer:
            continue
        if offer.up_to is None or choice.amount is None:
            return Attempt(kind="attempt", offer=offer, recalls=())
        if not 1 <= choice.amount <= offer.up_to:
            return ContentFailure(
                reason="bad_amount", detail=f"the amount is from 1 to {offer.up_to}"
            )
        return Attempt(kind="attempt", offer=offer, recalls=(), amount=choice.amount)
    return ContentFailure(reason="unknown_offer", detail="that offer is not listed")


def _go(choice: SocialChoice, situation: Situation) -> Go | ContentFailure:
    for place in situation.places:
        if place.label == choice.place:
            return Go(kind="go", place=place.entity, recalls=())
    return ContentFailure(reason="unknown_place", detail="that place is not listed")


def _sleep(choice: SocialChoice, situation: Situation) -> Sleep | ContentFailure:
    """Only a number of minutes is checked here; the bound and the place are the world's to decide (`ARC-72`)."""
    if not situation.sleep_offered:
        return ContentFailure(reason="unknown_offer", detail="sleeping is not offered now")
    if choice.minutes is None or choice.minutes < 1:
        return ContentFailure(
            reason="bad_amount", detail="sleep needs a number of minutes, 1 or more"
        )
    return Sleep(kind="sleep", minutes=choice.minutes, recalls=())


def _fill(choice: SocialChoice, fillables: tuple[Fillable, ...]) -> Fill | ContentFailure:
    """The listed filler the answer names checks its own fields; an F-number not listed is `unknown_fill`."""
    answer = choice.fill
    number = None if answer is None else answer.get("offer")
    listed = next((item for item in fillables if item.number == number), None)
    if answer is None or listed is None:
        return ContentFailure(reason="unknown_fill", detail="that F-number is not listed")
    checked = listed.filler.check(answer.get(listed.filler.key), listed.shown)
    if isinstance(checked, ContentFailure):
        return checked
    return Fill(
        kind="fill",
        action_type=checked.action_type,
        target=checked.target,
        payload=checked.payload,
        recalls=(),
    )


def _recalls(
    recalls: list[JsonValue], memory: MemorySection
) -> tuple[tuple[str, ...], tuple[Quoted, ...]] | ContentFailure:
    """The recalls as the tokens of the lines they quote (DM-20261128-4 A2'), with every quote the model claimed
    and what it resolved to; or `malformed_recall` for a shape other than `{"quote": "<words>"}` (never
    repaired). A quote is resolved by `MemorySection.quoted`: one line → that line's token; no line, or several,
    → the recall is rejected and left out of `recalls` (kept in `quoted`), and the answer itself stands."""
    tokens: dict[str, None] = {}
    claimed: list[Quoted] = []
    for recall in recalls:
        quote = recall.get("quote") if isinstance(recall, dict) and len(recall) == 1 else None
        if not isinstance(quote, str) or not quote.strip():
            return ContentFailure(
                reason="malformed_recall",
                detail='a recall is not {"quote": "<words of a memory line>"}',
            )
        found = memory.quoted(quote)
        if len(found) == 1:
            tokens.setdefault(found[0], None)
            claimed.append(Quoted(quote=quote, resolved=found[0], outcome="resolved"))
            continue
        if found:
            claimed.append(Quoted(quote=quote, resolved=None, outcome="ambiguous"))
            continue
        claimed.append(_traced(quote, memory, tokens))
    return tuple(tokens), tuple(claimed)


def _traced(quote: str, memory: MemorySection, tokens: dict[str, None]) -> Quoted:
    """A quote no citable line holds: if exactly one line of mine holds it, that line's recorded citations are
    followed back to another person's lines (operator ruling 2026-11-30, §11.20), which become recalls; a trace that
    reaches none is `own_line`, and a quote no line holds is `no_line`."""
    own = memory.own_lines_holding(quote)
    if len(own) != 1:
        return Quoted(quote=quote, resolved=None, outcome="own_line" if own else "no_line")
    sources, chain = memory.trace(own[0])
    if not sources:
        return Quoted(quote=quote, resolved=None, outcome="own_line", chain=chain)
    for source in sources:
        tokens.setdefault(source, None)
    return Quoted(quote=quote, resolved=None, outcome="traced", chain=chain, sources=sources)


def _with_recalls(
    proposal: Proposal, recalls: tuple[tuple[str, ...], tuple[Quoted, ...]]
) -> Proposal:
    return proposal.model_copy(update={"recalls": recalls[0], "quoted": recalls[1]})

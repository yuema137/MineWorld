"""`validate`: a parsed choice becomes a proposal, or a typed content failure (pr-s10-p6 §5.2.6, C6).

Every rule is one row of the table in §5.2.6, applied in order for the chosen `act`. Fields that do not belong to
the chosen act are ignored, not refused. A proposal names people and offers by id and position, never by label.
A recall is `{"fact": "<a fact the answer states>", "quote": "<words>"}` (`pr-dialogue-b2-fact-recalls.md` §1,
replacing DM-20261128-4 A2''s `{"quote"}`): any other shape is `malformed_recall`, never repaired. The controller
resolves the quote to the one citable shown line whose words contain it (or traces a line of mine back to its sources,
§11.20) and checks the fact against that line and against the words said (C1 to C4, `memory/attribution.py`). A recall
that passes is kept as that line's token (`[#N]` or `[#A-B]`). An act is never refused for its citations, with words or
without (`pr-spoken-claims.md` §3.1, #881): it stands, without the recalls that fail, and `quoted` records each. Only a
`fill`, which publishes a record, is `Unattributed` then: the consult re-asks it once, or finishes it under B2 §5
(`Unattributed.kept`). What words may not hold is `controller/said.py`'s. `forged_recall` is no longer raised; the reason stays so
that older decision logs parse.
"""

from __future__ import annotations

import re
from collections import Counter
from dataclasses import dataclass
from typing import Literal

from mineworld_sdk.wire.ids import ActionTypeId, EntityId, JsonValue
from pydantic import Field

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.choice import (
    WORDS_MAX_CHARS,
    ContentFailure,
    ContentReason,
    SocialChoice,
)
from mineworld_cognition.controller.fill.base import Fillable
from mineworld_cognition.controller.prompt import not_here
from mineworld_cognition.controller.said import identifier_in, invented_name
from mineworld_cognition.controller.situation import Offer, Situation
from mineworld_cognition.memory.attribution import (
    DEFAULT_LOCALE,
    FactWords,
    anchored,
    missing,
    uncovered,
    value_words,
)
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine, citable
from mineworld_cognition.memory.short_names import ShortNames

CITATION = re.compile(r"\[#[^\]]*\]")
DELIMITERS = ("<<<", ">>>")
WORDS_MAX_BYTES = 480
_NUMBERED = re.compile(r" \(\d+\)$")
"""What a second person of the same name has behind it in the list of who is here (`Situation.of`)."""

QuoteOutcome = Literal[
    "resolved",
    "no_line",
    "ambiguous",
    "own_line",
    "traced",
    "value_missing",
    "no_value",
    "fact_not_said",
]
"""`resolved` and `traced`: the recall is supported (C1 to C3 hold) by the line it resolved to, or by the `sources` a trace
through a line of mine reached (§11.20). `no_value` (B2 §3): supported by C1 alone, since every token of the fact was
in the words heard; never valid for gate criterion (e). `own_line` (§11.17): held only by a record of my own act or
words whose citations lead to no other person's line. `no_line`, `ambiguous`, `own_line`: no single line, so no line
states the fact. `value_missing`: the line does not state the fact (C1 or C2). `fact_not_said`: the words do not say
it (C3). Every outcome but `resolved`, `traced` and `no_value` leaves the recall out of `recalls`."""

SUPPORTED: frozenset[QuoteOutcome] = frozenset({"resolved", "traced", "no_value"})


def _empty(value: tuple[str, ...]) -> bool:
    return not value


def _blank(value: str) -> bool:
    return not value


class Quoted(CognitionModel):
    """One recall the model claimed (DM-20261128-4 A2'): its quote, and the token it resolved to, if any; for a
    traced quote (§11.20), the tokens visited (`chain`, starting at my own line) and the sources reached."""

    quote: str
    resolved: str | None
    outcome: QuoteOutcome
    fact: str = Field(default="", exclude_if=_blank)
    """The fact the recall claims (B2 §1); empty, and left out, in a record written before B2."""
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

    def delivered(self) -> str | None:
        """The words, said to `to`: what the attribution checks C3 and C4 read (B2 §3)."""
        return self.words


class Attempt(CognitionModel):
    kind: Literal["attempt"]
    offer: Offer
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""
    amount: int | None = None
    """The amount chosen for an offer with an `up_to`; `None` takes the offer as it stands."""

    def delivered(self) -> str | None:
        """None: an attempt delivers no words of the model's; the `words` field is not part of it."""
        return None


class Go(CognitionModel):
    """Set out for a listed place (`pr-le-leave-early.md` §0.4 item 3): one `walk-to`, which the world walks."""

    kind: Literal["go"]
    place: EntityId
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""

    def delivered(self) -> str | None:
        """None: this act delivers no words of the model's to anyone."""
        return None


class Sleep(CognitionModel):
    """Lie down to sleep here, for `minutes` (S35 N-e). The world decides whether that length is allowed here."""

    kind: Literal["sleep"]
    minutes: int
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""

    def delivered(self) -> str | None:
        """None: this act delivers no words of the model's to anyone."""
        return None


class End(CognitionModel):
    """Take leave of a conversation partner (pr-conversation-closings G1): one `end-conversation`, with `words` as
    the last line, or none when empty. The world decides whether the farewell, and its words, are allowed."""

    kind: Literal["end"]
    to: EntityId
    words: str
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""

    def delivered(self) -> str | None:
        """The last line, said to `to`, or None for a wordless farewell: what the attribution checks C3 and C4 read
        (B2 §3), as for a `say`."""
        return self.words or None


class Nothing(CognitionModel):
    kind: Literal["nothing"]
    recalls: tuple[str, ...]
    quoted: tuple[Quoted, ...] = Field(default=(), exclude_if=_no_quotes)
    """Every quote the answer claimed, resolved or rejected (DM-20261128-4 A2')."""

    def delivered(self) -> str | None:
        """None: this act delivers no words of the model's to anyone."""
        return None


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
    delivered_text: str | None = Field(default=None, exclude=True)
    """What the filler says this fill delivers to other people (`Filler.delivered`); not logged."""

    def delivered(self) -> str | None:
        """The text the filler declares delivered: what the attribution checks C3 and C4 read (B2 §3)."""
        return self.delivered_text


Proposal = Say | Attempt | End | Go | Sleep | Fill | Nothing
"""What the model proposed, validated. The only shapes a request may be built from (`ARC-72`, `INV-10`)."""


def validate(
    choice: SocialChoice,
    situation: Situation,
    memory: MemorySection,
    fillables: tuple[Fillable, ...] = (),
    *,
    heard: str = "",
    locale: str = DEFAULT_LOCALE,
    names_in: str | None = None,
    gone: str | None = None,
) -> Proposal | ContentFailure | Unattributed:
    """Applies §5.2.6's rules to one parsed answer, in table order for the chosen act. `fill` is checked by the
    listed filler it names (`fillables`); with none listed the parser has already refused it. Then the recalls are
    resolved and checked (B2 §3): `heard` is the words that triggered the answer (the trigger's), `locale` the seat's,
    which selects the stop list. A failing recall is left out of `recalls` and recorded in `quoted`; only a `fill` is
    `Unattributed` for it. `names_in` is everything the person was shown, for the name check; `None` leaves it off.
    `gone` is the name of who spoke to me, when they are not here any more. A person may be named as the page shows
    them, with the mark of a sleeper."""
    choice = choice.model_copy(update={"to": situation.person_called(choice.to)})
    if choice.act == "fill":
        proposal = _fill(choice, fillables)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "say":
        proposal = _say(choice, situation, gone)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "attempt":
        proposal = _attempt(choice, situation)
        if isinstance(proposal, ContentFailure):
            return proposal
    elif choice.act == "end":
        proposal = _end(choice, situation, gone)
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
    claims = _claims(choice.recalls)
    if isinstance(claims, ContentFailure):
        return claims
    delivered = proposal.delivered()
    spoken = None if delivered is None else value_words(delivered)
    names = people_on(situation, memory, heard, locale)
    reading = _Reading(value_words(heard), delivered, spoken, locale, names)
    judged = _attributed(proposal, claims, memory, reading)
    if isinstance(proposal, Fill):
        return judged
    if delivered is not None:
        refused = _unsayable(delivered, situation, heard, names_in, locale)
        if refused is not None:
            return refused
    return judged.checked if isinstance(judged, Unattributed) else judged


def _unsayable(
    words: str, situation: Situation, heard: str, names_in: str | None, locale: str
) -> ContentFailure | None:
    """The words hold an internal identifier, or the name of nobody the person was shown."""
    identifier = identifier_in(words, situation, heard)
    if identifier is not None:
        return ContentFailure(
            reason="leak", detail=f"the words contain the identifier {identifier}"
        )
    name = None if names_in is None else invented_name(words, names_in, locale)
    if name is None:
        return None
    return ContentFailure(
        reason="unknown_name",
        detail=f'the words name "{name}", and nothing I was shown holds a person or a place of that name',
    )


def _nobody(
    label: str | None, situation: Situation, gone: str | None, detail: str
) -> ContentFailure:
    """I did not say it, and why, as far as I can see it: who spoke to me is not here, or `label` is here and cannot be
    talked to. Any other name is not repeated: I may have made it up. Whom to speak to next is mine to choose."""
    if label is not None and label == gone:
        detail = f"I did not say it: {not_here(label)}"
    elif any(person.label == label for person in situation.present):
        detail = f"I did not say it: {label} is here, but I cannot talk to them now"
    return ContentFailure(reason="unknown_person", detail=detail)


def _say(choice: SocialChoice, situation: Situation, gone: str | None) -> Say | ContentFailure:
    label = choice.to
    # CC-d §4.4: a person the world refuses `talk` only while a line is in flight (`talk_after`, the hosted seat) may
    # be answered; the line is held until the floor is free (`hold`), then built against the world's re-offer.
    if label is None or (label not in situation.talk_to and label not in situation.talk_after):
        return _nobody(
            label, situation, gone, "I did not say it: the person is not one I can talk to"
        )
    entity = next((person.entity for person in situation.present if person.label == label), None)
    if entity is None:
        return ContentFailure(reason="unknown_person", detail="the person is not here")
    if choice.words == "":
        return ContentFailure(reason="empty_words", detail="there is nothing to say")
    refused = _words_refused(choice.words)
    if refused is not None:
        return refused
    return Say(kind="say", to=entity, words=choice.words, recalls=())


def _end(choice: SocialChoice, situation: Situation, gone: str | None) -> End | ContentFailure:
    """`end` names a person conversation offers me `end-conversation` with; its words may be empty (a wordless
    farewell), and otherwise are checked as `say`'s are."""
    label = choice.to
    if label is not None and label == gone and label not in situation.end_with:
        return _nobody(label, situation, gone, "")
    if not situation.end_with:
        return ContentFailure(
            reason="unknown_offer", detail="ending a conversation is not offered now"
        )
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
    place = situation.place_called(choice.place)
    if place is None:
        return ContentFailure(reason="unknown_place", detail="that place is not listed")
    return Go(kind="go", place=place.entity, recalls=())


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
        delivered_text=listed.filler.delivered(answer.get(listed.filler.key)),
    )


class Unattributed(CognitionModel):
    """A `fill` with a recall that fails C1 to C3, or a text that fails C4 (B2 §4): the consult re-asks it once with
    `failure`, or, when no re-ask is left or affordable, finishes it under §5 with `kept`."""

    failure: ContentFailure
    checked: Proposal
    """The proposal with every failing recall left out of `recalls` and recorded in `quoted` with its outcome; the
    words are never rewritten."""
    unsafe: bool
    """An unsupported or uncovered value carries a digit (a code, a number, a price)."""

    @property
    def kept(self) -> Proposal | None:
        """§5: `checked`, or `None` when `unsafe`: the act is then invalid and handed back, so a wrong number is never
        spoken as remembered."""
        return None if self.unsafe else self.checked


FACT_SHOWN_CHARS = 120
"""The most characters of a fact a re-ask's reason repeats."""
SPLIT_FACTS = (
    "A fact joined from different lines is several facts: give one recall for each fact, each quoting the line"
    " that states it."
)
"""Added to a re-ask's reason when a recall is unsupported (B2 §4: the reason names the failure). Probed on luna's
turn 7 of 2026-12-07, whose first answer joined the place and the code in one recall: 0/4 re-asked answers split
without it, 4/4 with it (`dialogue-memory-evidence/reask-probe-20261207/`)."""


@dataclass(frozen=True)
class _Claim:
    fact: str
    quote: str


@dataclass(frozen=True)
class _Reading:
    """What every recall of one answer is checked against: the words heard (`value_words` of the trigger's), the words
    said (`None` for an act that speaks nothing: C3 and C4 protect what is spoken), and the seat's locale."""

    heard: tuple[str, ...]
    said: str | None
    spoken: tuple[str, ...] | None
    """`value_words` of `said`."""
    locale: str
    names: ShortNames

    def fact(self, fact: str, text: str) -> FactWords:
        """The fact as it is compared with `text`: a person `text` calls by their first name is called so in it (#785)."""
        return FactWords.of(self.names.shorten(fact, text), self.heard, self.locale)


def people_on(situation: Situation, memory: MemorySection, heard: str, locale: str) -> ShortNames:
    """The people of the page whose first name alone names them: me, who is here, who spoke, and "People I know". Another
    of that name is looked for in the page's lines and in the words `heard`, which the page may cut."""
    here = Counter(_NUMBERED.sub("", person.label) for person in situation.present)
    known = Counter(line.text.split(":", 1)[0] for line in memory.lines if line.level == "L3")
    speaker = Counter([memory.speaker] if memory.speaker else [])
    everyone = (here | known | speaker) + Counter([situation.me])
    return ShortNames.of(everyone, (*(line.text for line in memory.lines), heard), locale)


@dataclass(frozen=True)
class _Resolved:
    """The lines a quote names: the one line it resolved to, or the sources a trace reached; none, with `outcome`."""

    lines: tuple[SectionLine, ...]
    traced: bool
    outcome: QuoteOutcome
    resolved: str | None = None
    chain: tuple[str, ...] = ()


@dataclass(frozen=True)
class _Checked:
    quoted: Quoted
    tokens: tuple[str, ...]
    """The lines the recall is kept as: empty unless it is supported."""
    covers: frozenset[str]
    """The value tokens a supported recall covers for C4."""
    failure: tuple[ContentReason, str] | None
    unsafe: bool
    """A failing recall whose fact has a digit-bearing value the lines do not state (§5's safety rule)."""


def _claims(recalls: list[JsonValue]) -> tuple[_Claim, ...] | ContentFailure:
    """Each recall as `{fact, quote}`, both non-blank strings, nothing else; any other shape, the retired `{"quote"}`
    and `{"memory": N}` included, is `malformed_recall`, never repaired (B2 §1)."""
    claims: list[_Claim] = []
    for recall in recalls:
        fact = recall.get("fact") if isinstance(recall, dict) and len(recall) == 2 else None
        quote = recall.get("quote") if isinstance(recall, dict) and len(recall) == 2 else None
        if not (
            isinstance(fact, str) and fact.strip() and isinstance(quote, str) and quote.strip()
        ):
            return ContentFailure(
                reason="malformed_recall",
                detail='a recall is not {"fact": "<a fact you state>", "quote": "<words of a memory line>"}',
            )
        claims.append(_Claim(fact=fact, quote=quote))
    return tuple(claims)


def _attributed(
    proposal: Proposal, claims: tuple[_Claim, ...], memory: MemorySection, reading: _Reading
) -> Proposal | Unattributed:
    """C1 to C3 per recall, then C4 over the words said (B2 §3). All hold: the proposal with the supported lines as its
    recalls. Otherwise `Unattributed`, its reason the first failure's, its detail every failure's."""
    checked = [_check(number, claim, memory, reading) for number, claim in enumerate(claims, 1)]
    tokens: dict[str, None] = {}
    covered: set[str] = set()
    for item in checked:
        if item.failure is None:
            tokens.update(dict.fromkeys(item.tokens))
            covered |= item.covers
    failures = [item.failure for item in checked if item.failure is not None]
    loose = () if reading.spoken is None else uncovered(reading.spoken, reading.heard, covered)
    if loose:
        failures.append(
            (
                "uncovered_value",
                f"your words say {', '.join(loose)}, which no recall states from the memory line it quotes; cite that line, or do not say it",
            )
        )
    kept = proposal.model_copy(
        update={"recalls": tuple(tokens), "quoted": tuple(item.quoted for item in checked)}
    )
    if not failures:
        return kept
    unsafe = bool(loose) or any(item.unsafe for item in checked)
    detail = "; ".join(text for _, text in failures)
    if any(reason == "unsupported_fact" for reason, _ in failures):
        detail = f"{detail}. {SPLIT_FACTS}"
    failure = ContentFailure(reason=failures[0][0], detail=detail)
    return Unattributed(failure=failure, checked=kept, unsafe=unsafe)


def _check(number: int, claim: _Claim, memory: MemorySection, reading: _Reading) -> _Checked:
    """One recall: resolved (§11.14, §11.17, §11.20), then C1 and C2 against each line it names (a traced recall is
    supported by the sources that state the fact), then C3 against the words said."""
    fact = FactWords.of(claim.fact, reading.heard, reading.locale)
    named = _resolve(claim.quote, memory)
    shown = (
        claim.fact if len(claim.fact) <= FACT_SHOWN_CHARS else claim.fact[:FACT_SHOWN_CHARS] + "…"
    )
    which = f'recall {number} ("{shown}")'
    if not named.lines:
        why = (
            "matches several memory lines"
            if named.outcome == "ambiguous"
            else "names no memory line"
        )
        return _failed(
            claim,
            named,
            named.outcome,
            fact,
            f"{which}: its quote {why} of what someone told you; quote the line that states it",
        )
    against = [
        (line, reading.fact(claim.fact, line.text), value_words(line.text)) for line in named.lines
    ]
    supporting = tuple(
        (line, as_named)
        for line, as_named, words in against
        if anchored(as_named, words) and not missing(as_named, words)
    )
    if not supporting:
        lacking = [
            missing(as_named, words) for _, as_named, words in against if anchored(as_named, words)
        ]
        why = f"does not state {', '.join(lacking[0])}" if lacking else "says nothing of it"
        return _failed(
            claim,
            named,
            "value_missing",
            fact,
            f"{which}: the line you quoted {why}; quote the line that states it",
        )
    unsaid = (
        ()
        if reading.said is None or reading.spoken is None
        else missing(reading.fact(claim.fact, reading.said), reading.spoken)
    )
    if unsaid:
        quoted = _quoted(claim, named, "fact_not_said")
        reason = f"{which}: your words do not say {', '.join(unsaid)}; cite only facts you state"
        return _Checked(quoted, (), frozenset(), ("fact_not_said", reason), unsafe=False)
    tokens = tuple(dict.fromkeys(line.citation.token() for line, _ in supporting))
    outcome: QuoteOutcome = (
        "no_value"
        if not any(as_named.values for _, as_named in supporting)
        else "traced"
        if named.traced
        else "resolved"
    )
    quoted = _quoted(claim, named, outcome, sources=tokens if named.traced else ())
    return _Checked(quoted, tokens, fact.values, None, unsafe=False)


def _failed(
    claim: _Claim, named: _Resolved, outcome: QuoteOutcome, fact: FactWords, reason: str
) -> _Checked:
    """A recall no line supports (`unsupported_fact`): unsafe when its fact carries a digit-bearing value."""
    return _Checked(
        _quoted(claim, named, outcome),
        (),
        frozenset(),
        ("unsupported_fact", reason),
        unsafe=bool(fact.digit_values()),
    )


def _quoted(
    claim: _Claim, named: _Resolved, outcome: QuoteOutcome, sources: tuple[str, ...] = ()
) -> Quoted:
    return Quoted(
        quote=claim.quote,
        resolved=named.resolved,
        outcome=outcome,
        fact=claim.fact,
        chain=named.chain,
        sources=sources,
    )


def _resolve(quote: str, memory: MemorySection) -> _Resolved:
    """The quote's one citable line (`MemorySection.quoted`); several is `ambiguous`. A quote no citable line holds: if
    exactly one line of mine holds it, its recorded citations are followed back to other people's lines (operator
    ruling 2026-11-30, §11.20); a trace that reaches none is `own_line`, and a quote no line holds is `no_line`."""
    found = memory.quoted(quote)
    if len(found) == 1:
        return _Resolved(memory.holding(quote), traced=False, outcome="resolved", resolved=found[0])
    if found:
        return _Resolved((), traced=False, outcome="ambiguous")
    own = memory.own_lines_holding(quote)
    if len(own) != 1:
        return _Resolved((), traced=False, outcome="own_line" if own else "no_line")
    sources, chain = memory.trace(own[0])
    if not sources:
        return _Resolved((), traced=True, outcome="own_line", chain=chain)
    return _Resolved(_lines(memory, sources), traced=True, outcome="traced", chain=chain)


def _lines(memory: MemorySection, tokens: tuple[str, ...]) -> tuple[SectionLine, ...]:
    """The citable shown lines of each token, in the tokens' order: one fact may stand on the page twice, and the two
    lines need not say the same (who bought it; what it cost)."""
    return tuple(
        line
        for token in tokens
        for line in memory.lines
        if citable(line) and line.citation.token() == token
    )

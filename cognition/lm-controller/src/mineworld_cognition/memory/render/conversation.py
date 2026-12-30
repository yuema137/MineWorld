"""The conversation pack's facts: `spoke {speaker, listener, utterance}`, `conversation-started
{speaker, listener}` and `conversation-ended {speaker, listener, first_line_at, last_line_at, lines, how}`
(action-duration D-AD-1: the end gives the conversation its extent in world time; pr-conversation-closings
D-CC-3: `how` it ended, absent before schema 2; pr-mc1-conversation-world: who was never answered, and
who left, schema 3)."""

from __future__ import annotations

from typing import Literal

from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityIdField

from mineworld_cognition.compress.summarize import clock, counted, day_number
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import (
    Payload,
    Rendered,
    counterparts,
    decode,
    fallback,
    quote,
)


class PersonRef(Payload):
    entity: EntityIdField
    entity_type: Literal["person"]


class Spoke(Payload):
    speaker: PersonRef
    listener: PersonRef
    utterance: str


class Started(Payload):
    speaker: PersonRef
    listener: PersonRef


class Farewell(Payload):
    by: PersonRef


class TookLeave(Payload):
    farewell: Farewell


class Departure(Payload):
    by: PersonRef
    walked_out: bool


class WentAway(Payload):
    departed: Departure


class Unanswered(Payload):
    speaker: PersonRef
    addressee: PersonRef


class Ended(Payload):
    speaker: PersonRef
    listener: PersonRef
    first_line_at: int
    last_line_at: int
    lines: int
    how: Literal["silence", "length", "begun-anew"] | TookLeave | WentAway = "silence"
    """How it ended (pr-conversation-closings D-CC-3, schema 2). A schema-1 payload has none: a silence."""
    unanswered: Unanswered | None = None
    """Who spoke and was never answered (schema 3); absent when nobody was left so."""


def _between(
    speaker: EntityId, listener: EntityId, me: EntityId, names: NameBook, verb: str
) -> str:
    """`I <verb> Bob`, `Bob <verb> me`, or `Bob <verb> Carol`."""
    if speaker == me:
        return f"I {verb} {names.person(listener)}"
    if listener == me:
        return f"{names.person(speaker)} {verb} me"
    return f"{names.person(speaker)} {verb} {names.person(listener)}"


SPOKEN_TO_ME = 700
SPOKEN_BY_ME = 600
OVERHEARD = 200
STARTED_WITH_ME = 400
STARTED_WITHOUT_ME = 150
ENDED_WITH_ME = 300
ENDED_WITHOUT_ME = 100
"""Base importance (pr-fg-b §5.4): a line addressed to me, said by me, overheard; a conversation I am in,
or one between others. A conversation's end ranks below its start and below the generic 500: what was said
is already held line by line, and the end adds only the extent (action-duration D-AD-1; structural
constants, never fitted, ARC-23)."""

EXCHANGE_KINDS: tuple[str, ...] = ("spoke",)
"""The event types that are words exchanged between two people. A record of one of them whose only
counterpart is someone is a line I said to them or they said to me (a `spoke` has two participants, so an
overheard line has two counterparts). Retrieval's speaker section and `consolidate`'s keepsakes read it
(pr-p6c-fgd §4.1, §4.2)."""


def spoke(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    payload = decode(Spoke, fact)
    if payload is None:
        return fallback(fact, me, names)
    speaker, listener = payload.speaker.entity, payload.listener.entity
    gist = f"{_between(speaker, listener, me, names, 'said to')}: {quote(payload.utterance)}"
    importance = SPOKEN_TO_ME if listener == me else SPOKEN_BY_ME if speaker == me else OVERHEARD
    return Rendered(gist, counterparts(fact, me), "notable", speaker == me, importance)


def conversation_started(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    payload = decode(Started, fact)
    if payload is None:
        return fallback(fact, me, names)
    speaker, listener = payload.speaker.entity, payload.listener.entity
    gist = _between(speaker, listener, me, names, "started talking with")
    importance = STARTED_WITH_ME if me in (speaker, listener) else STARTED_WITHOUT_ME
    return Rendered(gist, counterparts(fact, me), "notable", speaker == me, importance)


def conversation_ended(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    """`I talked with Bob, Day 1, 12:30\N{EN DASH}12:34 (4 exchanges)`, or `Bob talked with Carol, …`.

    The span and the count are written in recall's labelled fields (an episode's `Day n, HH:MM\N{EN DASH}HH:MM`,
    `Day n HH:MM` at each end when it crosses midnight, and `n exchanges`), so no other number stands in the line
    (pr-s10-p4 §5.5, AP4-4 (d))."""
    payload = decode(Ended, fact)
    if payload is None:
        return fallback(fact, me, names)
    speaker, listener = payload.speaker.entity, payload.listener.entity
    began = speaker == me
    first, last = payload.first_line_at, payload.last_line_at
    if day_number(last) == day_number(first):
        span = f"Day {day_number(first)}, {clock(first)}\N{EN DASH}{clock(last)}"
    else:
        span = f"Day {day_number(first)} {clock(first)} to Day {day_number(last)} {clock(last)}"
    if me == listener:
        speaker, listener = listener, speaker
    gist = f"{_between(speaker, listener, me, names, 'talked with')}, {span} ({counted(payload.lines, 'exchange')})"
    gist += _closing(payload.how, speaker, listener, me, names)
    if payload.unanswered is not None:
        by, to = payload.unanswered.addressee.entity, payload.unanswered.speaker.entity
        gist += f"; {_who(by, me, names)} did not answer {_whom(to, me, names)}"
    elif isinstance(payload.how, WentAway):
        gist += _departure(payload, fact.at, me, names)
    importance = ENDED_WITH_ME if me in (speaker, listener) else ENDED_WITHOUT_ME
    return Rendered(gist, counterparts(fact, me), "notable", began, importance)


def _who(person: EntityId, me: EntityId, names: NameBook) -> str:
    return "I" if person == me else names.person(person)


def _whom(person: EntityId, me: EntityId, names: NameBook) -> str:
    return "me" if person == me else names.person(person)


def _departure(payload: Ended, at: int, me: EntityId, names: NameBook) -> str:
    """`; Bob walked away while I was talking`, `; Bob left without answering me` or `; Bob left`: who left, and what
    the fact says of it (pr-mc1-conversation-world D-MC1-2). Mid-line when it is before the last line's end."""
    assert isinstance(payload.how, WentAway)
    by = payload.how.departed.by.entity
    speaker, listener = payload.speaker.entity, payload.listener.entity
    other = listener if by == speaker else speaker
    who = _who(by, me, names)
    if not payload.how.departed.walked_out:
        return f"; {who} left"
    if at < payload.last_line_at:
        talking = "I was" if other == me else f"{names.person(other)} was"
        return f"; {who} walked away while {talking} talking"
    return f"; {who} left without answering {_whom(other, me, names)}"


def _closing(
    how: Literal["silence", "length", "begun-anew"] | TookLeave | WentAway,
    speaker: EntityId,
    listener: EntityId,
    me: EntityId,
    names: NameBook,
) -> str:
    """How it ended, as the fact states it and nothing more (pr-conversation-closings C2): a farewell, by the one
    who took leave, `; I took leave` or `; Bob took leave`, so that a reason beside the line is read as the reason for
    leaving (#1005). Not "said goodbye": one may leave without a word, and the fact does not tell. A length closing,
    `; we talked until we had to stop`; a silence or a line begun anew adds nothing to the extent line."""
    if isinstance(how, TookLeave):
        by = how.farewell.by.entity
        return f"; {'I' if by == me else names.person(by)} took leave"
    if how == "length":
        we = "we" if me in (speaker, listener) else "they"
        return f"; {we} talked until {we} had to stop"
    return ""

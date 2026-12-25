"""Values that a remembered summary states as plain fact although only speech said them (`pr-spoken-claims.md` §5).

A summary a model writes may turn "Alice said the soup costs $9" into "the soup costs $9". A stored line that holds a
value, quotes nobody and names no person beside it is listed when a line of speech among the facts it stands for says
the value and no other of those facts does.
"""

from __future__ import annotations

import json
import re
from collections.abc import Sequence

from mineworld_sdk.wire.contract import PerceivedEvent

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.controller.log import DecisionRecord
from mineworld_cognition.inspect.claims.lines import line_of
from mineworld_cognition.inspect.claims.shown import SPEECH
from mineworld_cognition.inspect.claims.values import Value, values_of

SUMMARIES = ("L1", "L2")
_SPAN = re.compile(r"^Days? \d+.*?: ")
"""A summary line opens with its span of time and its place, which the renderer wrote, not the summary."""
_SENTENCE = re.compile(r"[^.;!?]+(?:\.\d+[^.;!?]*)*")


class Unattributed(CognitionModel):
    person: str
    value: str
    line: str


def unattributed(
    facts: Sequence[PerceivedEvent], decisions: Sequence[DecisionRecord], people: Sequence[str]
) -> tuple[Unattributed, ...]:
    found: dict[tuple[str, str, str], Unattributed] = {}
    for record in decisions:
        for line in record.input.memory.lines:
            if line.level not in SUMMARIES or SPEECH in line.text:
                continue
            for sentence in _SENTENCE.findall(_SPAN.sub("", line.text)):
                if any(name.split()[0] in sentence for name in people):
                    continue
                for value in values_of(sentence):
                    key = (record.seat, value.key, line.text)
                    if value.kind == "number" or key in found:
                        continue
                    ranges = [(int(r.first), int(r.last)) for r in line.citation.ranges]
                    if _only_said(value, facts, ranges):
                        found[key] = Unattributed(
                            person=record.seat, value=value.key, line=line.text
                        )
    return tuple(found.values())


def _only_said(
    value: Value, facts: Sequence[PerceivedEvent], ranges: Sequence[tuple[int, int]]
) -> bool:
    said = False
    for fact in facts:
        if not any(first <= int(fact.id) <= last for first, last in ranges):
            continue
        line = line_of(fact, ())
        if line is not None:
            said = said or any(_equal(value, other) for other in values_of(line.words))
        elif _states(fact, value):
            return False
    return said


def _states(fact: PerceivedEvent, value: Value) -> bool:
    """Whether a fact that is no speech holds the value: an amount in cents, or a clock time."""
    text = json.dumps(fact.payload.payload)
    if value.kind == "money":
        return re.search(rf"(?<!\d){value.amount}(?!\d)", text) is not None
    return any(_equal(value, other) for other in values_of(text))


def _equal(one: Value, other: Value) -> bool:
    return (one.kind, one.amount) == (other.kind, other.amount)

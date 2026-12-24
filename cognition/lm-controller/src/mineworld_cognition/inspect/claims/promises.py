"""Offers of an item that were not kept: "coffee's on its way", and none came (`pr-spoken-claims.md` §4.4).

A line that offers its listener an item by name, and whether the listener received that item within a world hour, from
anybody. A line whose hour the record does not hold is left out. English only; a reader's sample gives its error rate.
"""

from __future__ import annotations

import re
from collections.abc import Sequence

from mineworld_sdk.wire.contract import PerceivedEvent

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.inspect.claims.lines import Line
from mineworld_cognition.inspect.claims.owned import World, entity_of

WITHIN_S = 3600
_OFFER = re.compile(
    r"\bcoming (?:right )?up\b|\bon (?:its|the|their) way\b|\bhere(?:'s| is| are) your\b"
    r"|\b(?:i'll|i will|let me) (?:get|bring|grab|fetch|make|buy|give|pour|order|hand) (?:you|us)\b"
)


class Promise(CognitionModel):
    event: int
    speaker: str
    listener: str
    item: str
    kept: bool
    line: str


def promises(
    facts: Sequence[PerceivedEvent], lines: Sequence[Line], world: World
) -> tuple[Promise, ...]:
    received: list[tuple[int, str, str]] = []
    for fact in facts:
        body = fact.payload.payload
        if str(fact.event_type) == "items-transferred" and isinstance(body, dict):
            received.append((fact.at, str(body.get("to")), entity_of(body.get("item"))))
    end = max((fact.at for fact in facts), default=0)
    out: list[Promise] = []
    for line in lines:
        words = line.words.lower().replace("\u2019", "'")
        if line.at + WITHIN_S > end or not _OFFER.search(words):
            continue
        for item in world.items_named(words):
            out.append(
                Promise(
                    event=line.event,
                    speaker=world.people.get(line.speaker, line.speaker),
                    listener=world.people.get(line.listener, line.listener),
                    item=world.items[item],
                    kept=any(
                        line.at <= at <= line.at + WITHIN_S and (to, got) == (line.listener, item)
                        for at, to, got in received
                    ),
                    line=line.words,
                )
            )
    return tuple(out)

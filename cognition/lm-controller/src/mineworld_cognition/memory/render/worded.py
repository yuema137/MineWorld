"""The reader of an owner's wording (`ARC-396`; PR FR-1 C3): a worded fact, offer or refusal as one line.

The pack that owns a fact wrote its sentence for this seat's Person, with the entities and quantities as typed
references (`{0}`, `{1}`, …). The reader only substitutes them, from what this seat has perceived:

```text
entity    a name the seat has learned, else by its role: someone / somewhere / an item
kind      the item kind's name, from an `item-catalogue` it saw now or before, else "an item"
amount    value ÷ 10^scale after the unit's symbol, from the unit's disclosed record, else "an amount"
instant   Day n HH:MM
duration  whole minutes, rounded up ("33 minutes"), or hours and minutes
rule      the rule's title, in parentheses before the closing full stop
```

It needs no domain meaning: it never learns what money, a job or a rule is (`CLAUDE.md` §4 rules 2-3). A
reference it cannot resolve takes its generic label and is counted as a fallback; it never shows an id (P4-5).
"""

from __future__ import annotations

import math
import re
from collections.abc import Mapping
from dataclasses import dataclass, replace
from typing import TYPE_CHECKING

from mineworld_sdk.wire.contract import (
    AmountRef,
    DurationRef,
    EntityRef,
    InstantRef,
    KindRef,
    PerceivedEvent,
    Wording,
    WordingRef,
)
from mineworld_sdk.wire.ids import EntityId

from mineworld_cognition.compress.summarize import clock, day_number
from mineworld_cognition.memory.names import SOMEONE, SOMEWHERE, NameBook, one_line

if TYPE_CHECKING:
    from mineworld_cognition.memory.render import Rendered

AN_ITEM = "an item"
AN_AMOUNT = "an amount"
_PLACEHOLDER = re.compile(r"\{(\d+)\}")


@dataclass(frozen=True)
class Read:
    """A wording as this seat reads it, and how many of its references fell back to a generic label."""

    text: str
    fallbacks: int


def _entity(reference: EntityRef, names: NameBook) -> tuple[str, bool]:
    entity = reference.entity.id
    known = names.name(entity)
    if known is not None:
        return known, False
    label = {"place": SOMEWHERE, "item": AN_ITEM}.get(reference.entity.as_, SOMEONE)
    return label, True


def _amount(reference: AmountRef, names: NameBook) -> tuple[str, bool]:
    unit = names.unit(reference.amount.unit)
    if unit is None:
        return AN_AMOUNT, True
    value = reference.amount.value
    sign = "-" if value < 0 else ""
    whole, part = divmod(abs(value), 10**unit.scale)
    number = f"{whole}.{part:0{unit.scale}d}" if unit.scale else str(whole)
    return f"{sign}{unit.symbol}{number}", False


def duration(seconds: int) -> str:
    """Whole minutes, rounded up — a started minute counts — or hours and minutes past an hour."""
    minutes = max(1, math.ceil(seconds / 60))
    if minutes < 60:
        return f"{minutes} minute" if minutes == 1 else f"{minutes} minutes"
    hours, rest = divmod(minutes, 60)
    text = f"{hours} hour" if hours == 1 else f"{hours} hours"
    if rest:
        text += f" {rest} minute" if rest == 1 else f" {rest} minutes"
    return text


def _reference(
    reference: WordingRef, names: NameBook, kinds: Mapping[EntityId, str]
) -> tuple[str, bool]:
    match reference:
        case EntityRef():
            return _entity(reference, names)
        case KindRef():
            kind = EntityId(reference.kind)
            known = kinds.get(kind) or names.kind(kind) or names.name(kind)
            return (known, False) if known is not None else (AN_ITEM, True)
        case AmountRef():
            return _amount(reference, names)
        case InstantRef():
            at = reference.instant
            return f"Day {day_number(at)} {clock(at)}", False
        case DurationRef():
            return duration(reference.duration), False


def read(wording: Wording, names: NameBook, kinds: Mapping[EntityId, str] | None = None) -> Read:
    """The wording's text with each `{n}` replaced from this seat's names and units — and item kind names from
    `kinds`, the observation's `item-catalogue` where one is at hand — and its rule appended."""
    fallbacks = 0
    known_kinds: Mapping[EntityId, str] = {} if kinds is None else kinds

    def substitute(match: re.Match[str]) -> str:
        nonlocal fallbacks
        text, fell_back = _reference(wording.refs[int(match.group(1))], names, known_kinds)
        fallbacks += fell_back
        return one_line(text)

    text = _PLACEHOLDER.sub(substitute, wording.text)
    if wording.rule is not None:
        title = one_line(wording.rule.title)
        text = f"{text[:-1]} ({title})." if text.endswith(".") else f"{text} ({title})"
    return Read(text, fallbacks)


def render_worded(fact: PerceivedEvent, me: EntityId, names: NameBook) -> Rendered:
    """A worded fact's L0 record: the owner's sentence, read. Everything else — counterparts, salience, whether it
    is mine, the base importance — is what its renderer said before it was worded (the generic one's where it has
    none), so a pack that starts wording a fact changes the line and nothing else about the record (C3 review
    item)."""
    from mineworld_cognition.memory.render import RENDERERS, generic

    base = RENDERERS.get(fact.event_type, generic)(fact, me, names)
    if fact.wording is None:
        return base
    worded = read(fact.wording, names)
    return replace(base, gist=worded.text, fallback=worded.fallbacks > 0)

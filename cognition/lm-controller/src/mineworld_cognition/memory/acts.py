"""One act is one memory line (#941).

One purchase is three facts: `sold`, `money-transferred` and `items-transferred`. Their packs word each of them, and the
first sentence says all the others say. A fact is `repeated` when an earlier line already says it:

```text
one act         both facts were caused by the same action
same parties    both name the same participants
another kind    this act has told no fact of its kind yet: a second loaf is a second purchase
nothing new     each reference of its sentence (a person, a place, a kind of item, an amount) is in the earlier one, and
                it holds nothing beside its references that could be new: no number, no quoted words, no rule
```

A repeated fact is `ambient`: held and citable by its id, but no line, no moment of its day and no exchange of its own.
**Only references are compared, never verbs.** A sentence that differs from an earlier one of its act by its verb alone
("I could not pay {0}" after "{0} was deducted from my pay") is hidden. No shipped act does this. A pack that needs both
lines gives the second a reference, a number or a rule of its own.

No kind of fact is named here, so it holds for every pack. A fact without a wording never repeats another: without
typed references nothing says what it states. Nor does a fuller sentence that comes after a shorter one: both stay.

The sentences of the newest act are a `meta` row of the seat, so what is remembered does not depend on how the facts
were cut into frames.
"""

from __future__ import annotations

import re
from dataclasses import replace

from mineworld_sdk.wire.contract import ActionCause, PerceivedEvent, Wording
from mineworld_sdk.wire.ids import ActionIdField, EntityIdField, EventTypeIdField

from mineworld_cognition.backend.model import CognitionModel
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.render import Rendered

ACT_META = "act"
REPEATED = 50
"""The most a repeated fact is worth to retention: what an `ambient` record is (`memory.render`)."""
_OWN_WORDS = re.compile(r"\d|«")
_PLACEHOLDER = re.compile(r"\{\d+\}")


class Sentence(CognitionModel):
    """What one line of an act states: between whom, and every typed reference."""

    parties: tuple[EntityIdField, ...]
    refs: tuple[str, ...]


class Act(CognitionModel):
    """The newest act of which this seat holds a line."""

    action: ActionIdField
    said: tuple[Sentence, ...]
    kinds: tuple[EventTypeIdField, ...]
    """The kinds of fact it has told, the repeated ones too."""


class Acts:
    """The act whose facts are being taken in. Used inside the caller's transaction."""

    def __init__(self, store: SeatView) -> None:
        self._store = store
        try:
            self._act: Act | None = Act.model_validate_json(store.meta(ACT_META))
        except KeyError:
            self._act = None

    def told(self, fact: PerceivedEvent, rendered: Rendered) -> Rendered:
        """`rendered`, or the same as `ambient` when an earlier line of this act already says it."""
        cause, wording = fact.caused_by, fact.wording
        if not isinstance(cause, ActionCause) or wording is None or rendered.salience != "notable":
            return rendered
        act = self._act
        if act is None or act.action != cause.action:
            act = Act(action=cause.action, said=(), kinds=())
        sentence = _sentence(fact, wording)
        repeated = (
            fact.event_type not in act.kinds
            and not _own_words(wording)
            and any(_covers(earlier, sentence) for earlier in act.said)
        )
        self._act = Act(
            action=act.action,
            said=act.said if repeated else (*act.said, sentence),
            kinds=(*act.kinds, fact.event_type),
        )
        self._store.set_meta(ACT_META, self._act.model_dump_json())
        if not repeated:
            return rendered
        return replace(rendered, salience="ambient", importance=min(rendered.importance, REPEATED))


def _sentence(fact: PerceivedEvent, wording: Wording) -> Sentence:
    return Sentence(
        parties=tuple(sorted(set(fact.participants))),
        refs=tuple(sorted({reference.model_dump_json() for reference in wording.refs})),
    )


def _covers(earlier: Sentence, sentence: Sentence) -> bool:
    return (
        bool(sentence.refs)
        and earlier.parties == sentence.parties
        and set(sentence.refs) <= set(earlier.refs)
    )


def _own_words(wording: Wording) -> bool:
    """Whether the sentence holds something no reference carries: "3 loaves", «…», a rule's title."""
    return (
        wording.rule is not None
        or _OWN_WORDS.search(_PLACEHOLDER.sub("", wording.text)) is not None
    )

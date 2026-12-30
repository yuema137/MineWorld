"""The two-part answer: what I say and what I do (`pr-da-words-and-act.md` D-DA-1), its schema, parser and checks.

```text
talk     say | end | none                          speaking part: a line, a farewell (words may be empty), or nothing
to, words                                          whom I speak to, and what I say
act      attempt | go | sleep | fill | nothing     acting part, with its own fields: offer, amount, place, minutes, fill
why                                                why I do it, where reasons are kept (D-DA-2)
recalls  last (#812): they judge the words, and a fill's own text
```

Each half is judged by `validate`, as the one-act answer it would be alone, so its rules live in one place. The recalls go
with the words. A `fill` publishes text of its own: it is judged by the recalls whose fact it states and by those the words
do not state, never by the words. Any other act is judged by no recall (#881).

A re-ask carries the schema of the open half only (`parts_schema`), so a half that was accepted cannot be answered again.
"""

from __future__ import annotations

from typing import Annotated, Literal

from mineworld_sdk.wire.ids import JsonValue
from pydantic import Field, ValidationError

from mineworld_cognition.backend.model import CognitionModel, Completion, CompletionRequest
from mineworld_cognition.controller.choice import (
    RECALL_SCHEMA,
    RECALLS_MAX,
    WHY_SCHEMA,
    WORDS_MAX_CHARS,
    ContentFailure,
    SocialChoice,
    mismatch,
    read_object,
    take_why,
)
from mineworld_cognition.controller.fill.base import Fillable
from mineworld_cognition.controller.situation import Offer, Situation
from mineworld_cognition.controller.validate import Proposal, Unattributed, people_on, validate
from mineworld_cognition.memory.attribution import FactWords, missing, value_words
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.memory.short_names import ShortNames

type Judged = Proposal | ContentFailure | Unattributed

OWN_OFFER: dict[str, frozenset[str]] = {
    "say": frozenset({"talk"}),
    "end": frozenset({"end-conversation"}),
    "go": frozenset({"walk-to"}),
    "sleep": frozenset({"sleep", "sleep-until"}),
}
"""The action types that name the same act as the answer: an `offer` of one of them beside it says nothing new."""


class PartsChoice(CognitionModel):
    """What the model answers when an answer may hold words and an act. A re-ask's answer holds one half's keys only."""

    talk: Literal["say", "end", "none"] | None = None
    to: str | None = None
    words: Annotated[str, Field(max_length=WORDS_MAX_CHARS)] = ""
    act: Literal["attempt", "go", "sleep", "fill", "nothing"] | None = None
    offer: int | None = None
    amount: int | None = None
    place: str | None = None
    minutes: int | None = None
    fill: dict[str, JsonValue] | None = None
    why: str | None = None
    recalls: list[JsonValue] = Field(default_factory=list[JsonValue], max_length=RECALLS_MAX)


def parts_schema(
    situation: Situation,
    fillables: tuple[Fillable, ...],
    *,
    words: bool,
    act: bool,
    reasons: bool = False,
) -> dict[str, JsonValue]:
    """The schema of one request: the open halves' keys, every one required, closed, `recalls` last."""
    properties: dict[str, JsonValue] = {}
    if words:
        properties["talk"] = {
            "type": "string",
            "enum": ["say", *(["end"] if situation.end_with else []), "none"],
        }
        properties["to"] = {"type": ["string", "null"]}
        properties["words"] = {"type": "string", "maxLength": WORDS_MAX_CHARS}
    if act:
        properties["act"] = {"type": "string", "enum": [*acts(situation, bool(fillables))]}
        properties["offer"] = {"type": ["integer", "null"]}
        if any(offer.up_to for offer in situation.offers):
            properties["amount"] = {"type": ["integer", "null"]}
        if situation.places:
            properties["place"] = {"type": ["string", "null"]}
        if situation.sleep_offered:
            properties["minutes"] = {"type": ["integer", "null"]}
        if fillables:
            properties["fill"] = _fill_schema(fillables)
        if reasons:
            properties["why"] = WHY_SCHEMA
    if words or fillables:
        properties["recalls"] = {"type": "array", "items": RECALL_SCHEMA, "maxItems": RECALLS_MAX}
    return {
        "type": "object",
        "additionalProperties": False,
        "required": [*properties],
        "properties": properties,
    }


def asks_words(request: CompletionRequest) -> bool:
    """Whether `request` asks for the words half (`parts_schema`)."""
    schema = request.output_schema
    properties = schema.get("properties") if isinstance(schema, dict) else None
    return isinstance(properties, dict) and "talk" in properties


def acts(situation: Situation, fill: bool) -> list[str]:
    """The acts this situation leaves me, in the order the prompt names them."""
    return [
        "attempt",
        *(["go"] if situation.places else []),
        *(["sleep"] if situation.sleep_offered else []),
        *(["fill"] if fill else []),
        "nothing",
    ]


def _fill_schema(fillables: tuple[Fillable, ...]) -> dict[str, JsonValue]:
    """As `choice.with_fill`'s: the F-number, and each listed filler's fields under its key."""
    fields: dict[str, JsonValue] = {
        "offer": {"type": "string", "enum": [item.number for item in fillables]}
    }
    for item in fillables:
        fields[item.filler.key] = item.filler.schema()
    return {
        "type": ["object", "null"],
        "additionalProperties": False,
        "required": [*fields],
        "properties": fields,
    }


def parse_parts(
    completion: Completion, *, words: bool, act: bool, reasons: bool = False
) -> PartsChoice | ContentFailure:
    """Reads the answer, as `parse_choice` does. A half that is open must be there; the keys of a half that is not are
    dropped, so an accepted half is never read a second time."""
    loaded = read_object(completion)
    if isinstance(loaded, ContentFailure):
        return loaded
    loaded, unasked = take_why(loaded, asked=reasons)
    try:
        choice = PartsChoice.model_validate(loaded)
    except ValidationError as error:
        first = error.errors()[0]
        where = ".".join(str(part) for part in first["loc"])
        return mismatch(completion, f"{where or 'answer'}: {first['type']}")
    if unasked:
        return mismatch(completion, "why: extra_forbidden")
    for name, needed in (("talk", words), ("act", act)):
        if needed and getattr(choice, name) is None:
            return mismatch(completion, f"{name}: missing")
    return choice.model_copy(
        update=({} if words else {"talk": None}) | ({} if act else {"act": None})
    )


def judged(
    choice: PartsChoice,
    situation: Situation,
    memory: MemorySection,
    fillables: tuple[Fillable, ...],
    *,
    heard: str,
    locale: str,
    names_in: str | None = None,
    gone: str | None = None,
) -> tuple[Judged | None, Judged | None]:
    """The words half and the act half, each judged alone; `None` for a half that is not in the answer, `talk: none`
    and `act: nothing` included. `names_in` and `gone`: as `validate`'s."""

    def alone(part: SocialChoice) -> Judged:
        return validate(
            part,
            situation,
            memory,
            fillables,
            heard=heard,
            locale=locale,
            names_in=names_in,
            gone=gone,
        )

    speaks = choice.talk in ("say", "end")
    fills = choice.act == "fill"
    names = people_on(situation, memory, heard, locale)
    mine, others = (
        _shared(choice, heard, locale, names) if speaks and fills else (choice.recalls, [])
    )
    words = act = None
    if choice.talk == "say" or choice.talk == "end":
        words = alone(
            SocialChoice(
                act=choice.talk, to=choice.to, words=choice.words, offer=None, recalls=mine
            )
        )
    if choice.act is not None and choice.act != "nothing":
        part = SocialChoice(
            act=choice.act,
            to=None,
            words="",
            offer=choice.offer,
            recalls=choice.recalls if fills and not speaks else others,
            place=choice.place,
            amount=choice.amount,
            minutes=choice.minutes,
            fill=choice.fill,
        )
        act = alone(part)
        if fills and speaks:
            also = _stated(mine, _delivered(act), heard, locale, names)
            if also:
                act = alone(part.model_copy(update={"recalls": [*others, *also]}))
    return words, act


def _shared(
    choice: PartsChoice, heard: str, locale: str, names: ShortNames
) -> tuple[list[JsonValue], list[JsonValue]]:
    """The recalls the words are judged by, and those left to the fill beside them: a fact the words do not state is
    the fill's. A recall of no usable shape stays with the words, whose check names it."""
    mine = _stated(choice.recalls, choice.words, heard, locale, names)
    shapeless = [recall for recall in choice.recalls if _fact(recall) is None]
    rest = [recall for recall in choice.recalls if recall not in mine and recall not in shapeless]
    return [*mine, *shapeless], rest


def _stated(
    recalls: list[JsonValue], text: str | None, heard: str, locale: str, names: ShortNames
) -> list[JsonValue]:
    if text is None:
        return []
    said = value_words(text)
    return [
        recall
        for recall in recalls
        if (fact := _fact(recall)) is not None
        and not missing(FactWords.of(names.shorten(fact, text), value_words(heard), locale), said)
    ]


def _fact(recall: JsonValue) -> str | None:
    fact = recall.get("fact") if isinstance(recall, dict) else None
    return fact if isinstance(fact, str) else None


def _delivered(act: Judged) -> str | None:
    if isinstance(act, ContentFailure):
        return None
    return (act.checked if isinstance(act, Unattributed) else act).delivered()


def unused_fields(answer: JsonValue, offers: tuple[Offer, ...]) -> tuple[str, ...]:
    """The fields of one answer, of either form, that belong to nothing it chose: ignored, never refused, and counted
    (`unused_field`). An `offer` that names the same act as the answer (`OWN_OFFER`) is not one of them."""
    if not isinstance(answer, dict):
        return ()
    chosen = {str(answer.get("act")), str(answer.get("talk"))}
    speaks = bool(chosen & {"say", "end"})
    unused = [
        name
        for name, owner in (
            ("amount", "attempt"),
            ("place", "go"),
            ("minutes", "sleep"),
            ("fill", "fill"),
        )
        if answer.get(name) is not None and owner not in chosen
    ]
    number = answer.get("offer")
    if number is not None and "attempt" not in chosen:
        named = next((offer.action_type for offer in offers if offer.number == number), None)
        same = frozenset[str]().union(*(OWN_OFFER.get(act, frozenset()) for act in chosen))
        if named not in same:
            unused.append("offer")
    unused += [name for name in ("to", "words") if answer.get(name) and not speaks]
    return tuple(unused)

"""`SocialChoice`, its JSON Schema, and the parser (pr-s10-p6 §§5.2.5, 5.2.6, C6).

A model's answer is parsed here and nowhere else. The schema is written out by hand as a JSON value and kept
as a golden file, so a change is reviewed. `parse_choice` reads only the completion's text and its finish; it
never looks at a world. Its failures are typed (`ContentFailure`), and the reasons are the table's ten rows
(D-P6b-4: the design says "nine" in C6 and lists ten in §5.2.6; the table is the authority).
"""

from __future__ import annotations

import json
import re
from typing import Annotated, Literal

from mineworld_sdk.wire.ids import JsonValue
from pydantic import Field, ValidationError

from mineworld_cognition.backend.model import CognitionModel, Completion
from mineworld_cognition.memory.provenance import WHY_MAX_CHARS, Reason

WORDS_MAX_CHARS = 480
RECALLS_MAX = 8
FENCE = "```"

ContentReason = Literal[
    "not_json",
    "schema",
    "truncated",
    "refused",
    "unknown_person",
    "empty_words",
    "words_too_long",
    "unknown_offer",
    "unknown_place",
    "bad_amount",
    "forged_recall",
    "malformed_recall",
    "leak",
    "unknown_fill",
    "no_lines",
    "unknown_item",
    "duplicate_item",
    "price_out_of_range",
    "basis_out_of_range",
    "unsupported_fact",
    "fact_not_said",
    "uncovered_value",
    "unknown_name",
]
"""The content failure reasons of §5.2.6, one per row of its table; then six of a filler's (S31-d §5.8.3,
`ARC-183`): an F-number not listed, then the `publish-notice` filler's checks; then the three attribution reasons
(`pr-dialogue-b2-fact-recalls.md` §4): a recall whose line does not state its fact (C1, C2), a fact the words do not
say (C3), and a spoken number no supported fact covers (C4); raised for a `fill` only, since a line is never refused for
its citations (`pr-spoken-claims.md` §3.1); then a name nobody bears, in words (`controller/said.py`)."""


class SocialChoice(CognitionModel):
    """What the model answers. Strict and closed; `words` and `recalls` are bounded for the model too."""

    act: Literal["say", "attempt", "end", "go", "sleep", "fill", "nothing"]
    """`end` (pr-conversation-closings G1): take leave of `to`, saying `words` last if not empty."""
    to: str | None
    words: Annotated[str, Field(max_length=WORDS_MAX_CHARS)]
    offer: int | None
    recalls: Annotated[list[JsonValue], Field(max_length=RECALLS_MAX)]
    """Each `{"fact": "<a fact the answer states>", "quote": "<words of the line that states it>"}`
    (`pr-dialogue-b2-fact-recalls.md` §1): the shape is judged by `validate`, never loosened here."""
    place: str | None = None
    """`go`: a place listed under "Places I can walk to" (LE-c). Absent from an answer to the base schema."""
    amount: int | None = None
    """`attempt` of an offer listed "(up to N)": how much, 1 … N (LE-c). Absent from the base schema."""
    minutes: int | None = None
    """`sleep` (S35 N-e): how many world minutes to lie down for. Absent from an answer to the base schema."""
    fill: dict[str, JsonValue] | None = None
    """`fill` (S31-d): `{"offer": "F1", <the filler's key>: <its fields>}`. Accepted only when a filler is
    listed (`parse_choice`); absent from an answer to a schema without fillers."""
    why: str | None = None
    """Why I do it, in my own words (`pr-da-words-and-act.md` D-DA-2). Accepted only where it is asked for."""


SUPPORT = frozenset({"recalls"})
"""The keys an answer can be used without: they say what it rests on, never what it does."""


class ContentFailure(CognitionModel):
    reason: ContentReason
    detail: str


RECALL_SCHEMA: dict[str, JsonValue] = {
    "type": "object",
    "additionalProperties": False,
    "required": ["fact", "quote"],
    "properties": {"fact": {"type": "string"}, "quote": {"type": "string"}},
}
"""One recall per stated fact (`pr-dialogue-b2-fact-recalls.md` §1): the fact as the answer states it, and words
copied from the one memory line shown that states it; the controller finds the line and checks the fact against it."""

SOCIAL_CHOICE_SCHEMA: dict[str, JsonValue] = {
    "type": "object",
    "additionalProperties": False,
    "required": ["act", "to", "words", "offer", "recalls"],
    "properties": {
        "act": {"type": "string", "enum": ["say", "attempt", "nothing"]},
        "to": {"type": ["string", "null"]},
        "words": {"type": "string", "maxLength": WORDS_MAX_CHARS},
        "offer": {"type": ["integer", "null"]},
        "recalls": {"type": "array", "items": RECALL_SCHEMA, "maxItems": RECALLS_MAX},
    },
}
"""The schema every decision request carries (§5.2.5). Generated once, committed as a golden (C6)."""

LAST = "recalls"
"""The key every schema ends with (#812). Strict structured output produces the keys in the schema's order, and the
prompt describes and shows `recalls` as the object's last key. With keys after it, a model that has just written
`"recalls": []` wants to close the object, the grammar refuses `}`, and the one thing it may still write is JSON
whitespace: on luna that ran to `max_output_tokens` (`finish: length`, then a re-ask) in 17 of 201 calls of CC-b's
Gate 1 and 19 of 2 131 of round 1, every time right after `recalls`. Probe: 8 of 51 padded as recorded, 0 of 51 with
`recalls` last (`research-use/evidence/f4-812/`)."""


def _recalls_last(schema: dict[str, JsonValue]) -> dict[str, JsonValue]:
    """`schema` with `recalls` moved to the end of its `properties` and `required`; the same schema otherwise (a JSON
    object's member order carries no meaning to a validator, only to a model that generates in that order)."""
    properties, required = schema["properties"], schema["required"]
    assert isinstance(properties, dict) and isinstance(required, list)
    ordered = {key: value for key, value in properties.items() if key != LAST}
    ordered[LAST] = properties[LAST]
    return {
        **schema,
        "required": [key for key in required if key != LAST] + [LAST],
        "properties": ordered,
    }


def choice_schema(
    *, go: bool, amount: bool, sleep: bool = False, end: bool = False
) -> dict[str, JsonValue]:
    """The schema of one request: the base schema when the seat can neither walk to a listed place, choose an
    amount, sleep, nor end a conversation, so such a request is the same as before; otherwise the base schema with
    the `go` act and the `place` and `amount` keys (`pr-le-leave-early.md` §0.4 and §0.5), and with the `sleep` act
    and its `minutes` key when sleep is offered (S35 N-e, §4.7). A seat without the sleep pack keeps the LE-c schema.

    `end` (pr-conversation-closings G1): conversation offers me `end-conversation`. It adds only the `end` act, which
    uses the base keys `to` and `words`; with nothing else offered, the schema is the base schema with that one act
    more."""
    if not go and not amount and not sleep:
        if not end:
            return SOCIAL_CHOICE_SCHEMA
        base = SOCIAL_CHOICE_SCHEMA["properties"]
        assert isinstance(base, dict)
        return {
            **SOCIAL_CHOICE_SCHEMA,
            "properties": {
                **base,
                "act": {"type": "string", "enum": ["say", "attempt", "end", "nothing"]},
            },
        }
    acts: list[JsonValue] = [
        "say",
        "attempt",
        *(["end"] if end else []),
        *(["go"] if go else []),
        *(["sleep"] if sleep else []),
        "nothing",
    ]
    required: list[JsonValue] = ["act", "to", "words", "offer", "recalls", "place", "amount"]
    properties: dict[str, JsonValue] = {
        "act": {"type": "string", "enum": acts},
        "to": {"type": ["string", "null"]},
        "words": {"type": "string", "maxLength": WORDS_MAX_CHARS},
        "offer": {"type": ["integer", "null"]},
        "recalls": {"type": "array", "items": RECALL_SCHEMA, "maxItems": RECALLS_MAX},
        "place": {"type": ["string", "null"]},
        "amount": {"type": ["integer", "null"]},
    }
    if sleep:
        required.append("minutes")
        properties["minutes"] = {"type": ["integer", "null"]}
    return _recalls_last(
        {
            "type": "object",
            "additionalProperties": False,
            "required": required,
            "properties": properties,
        }
    )


def with_fill(
    schema: dict[str, JsonValue], fields: list[tuple[str, str, dict[str, JsonValue]]]
) -> dict[str, JsonValue]:
    """`schema` with the `fill` act and its one required, nullable `fill` property (S31-d §5.8.3): `offer` is one
    of the listed F-numbers, and each listed filler's key holds its fields. `fields` is `(number, key, schema)`
    per listed filler. Every object closed and every property required, so strict providers take it."""
    properties = schema["properties"]
    required = schema["required"]
    assert isinstance(properties, dict) and isinstance(required, list)
    act = properties["act"]
    assert isinstance(act, dict)
    acts = act["enum"]
    assert isinstance(acts, list)
    fill_properties: dict[str, JsonValue] = {
        "offer": {"type": "string", "enum": [number for number, _, _ in fields]}
    }
    for _, key, fragment in fields:
        fill_properties[key] = fragment
    fill: dict[str, JsonValue] = {
        "type": ["object", "null"],
        "additionalProperties": False,
        "required": ["offer", *(key for _, key, _ in fields)],
        "properties": fill_properties,
    }
    extended: dict[str, JsonValue] = {
        **properties,
        "act": {**act, "enum": [*acts[:-1], "fill", acts[-1]]},
        "fill": fill,
    }
    return _recalls_last({**schema, "required": [*required, "fill"], "properties": extended})


WHY_SCHEMA: dict[str, JsonValue] = {"type": ["string", "null"], "maxLength": WHY_MAX_CHARS}


def with_why(schema: dict[str, JsonValue]) -> dict[str, JsonValue]:
    """`schema` with a required, nullable `why` after the act's own fields and before `recalls`."""
    properties, required = schema["properties"], schema["required"]
    assert isinstance(properties, dict) and isinstance(required, list)
    return _recalls_last(
        {
            **schema,
            "required": [*required, "why"],
            "properties": {**properties, "why": WHY_SCHEMA},
        }
    )


def take_why(answer: dict[str, JsonValue], *, asked: bool) -> tuple[dict[str, JsonValue], bool]:
    """`answer` with a `why` that is usable or `None`: a reason of another shape, or a long one, never costs a person
    their act. Second: whether there is a `why` that was not asked for, which is refused as any other key is."""
    if "why" not in answer:
        return answer, False
    if not asked:
        return {key: value for key, value in answer.items() if key != "why"}, True
    why = answer["why"]
    return {**answer, "why": Reason.clean(why) if isinstance(why, str) else None}, False


TRUNCATED = ContentFailure(reason="truncated", detail="the answer hit the output limit")


def parse_choice(
    completion: Completion, *, fillers: bool = False, reasons: bool = False
) -> SocialChoice | ContentFailure:
    """Reads the answer. Truncation (but see `_cut`) and refusal come from the finish; otherwise the text must be one JSON
    object (after one optional enclosing code fence), and it must match the choice model strictly.

    Without a listed filler (`fillers` false) the `fill` act and key are refused exactly as before they
    existed (I-d-8), and so is `why` where no reason is asked for (`reasons` false)."""
    loaded = read_object(completion)
    if isinstance(loaded, ContentFailure):
        return loaded
    loaded, unasked = take_why(loaded, asked=reasons)
    extra = False
    if not fillers:
        # As before fillers: `act` is the first field, so its literal error is the first error; an extra `fill`
        # key is reported only when every field is valid, as pydantic orders it.
        if loaded.get("act") == "fill":
            return ContentFailure(reason="schema", detail="act: literal_error")
        extra = "fill" in loaded
        loaded = {key: value for key, value in loaded.items() if key != "fill"}
    try:
        choice = SocialChoice.model_validate(loaded)
    except ValidationError as error:
        first = error.errors()[0]
        where = ".".join(str(part) for part in first["loc"])
        return mismatch(completion, f"{where or 'answer'}: {first['type']}")
    if extra:
        return ContentFailure(reason="schema", detail="fill: extra_forbidden")
    if unasked:
        return mismatch(completion, "why: extra_forbidden")
    return choice


def mismatch(completion: Completion, detail: str) -> ContentFailure:
    """Why a JSON object is no answer. One the output limit cut lacks the keys that were still to come: it was cut."""
    if completion.finish == "length":
        return TRUNCATED
    return ContentFailure(reason="schema", detail=detail)


def _cut(text: str) -> dict[str, JsonValue] | None:
    """An answer of either form that the output limit cut inside its `SUPPORT` (`pr-spoken-claims.md` §3.4): every key
    before it is whole, so the answer is used with the recalls that are. Anything cut earlier is `None`; nothing is
    completed."""
    text = text.strip().removeprefix(FENCE).removeprefix("json").lstrip()
    found: dict[str, JsonValue] = {}
    at = 1
    while text.startswith("{") and (key := re.compile(r'[\s,]*("\w+")\s*:\s*').match(text, at)):
        name = key[1][1:-1]
        try:
            found[name], at = json.JSONDecoder().raw_decode(text, key.end())
        except json.JSONDecodeError:
            if name not in SUPPORT:
                return None
            found[name] = _whole_items(text[key.end() :])
            at = len(text)
    if at > len(text) or found.keys().isdisjoint(SUPPORT) or text[at:].strip() not in ("", "}"):
        return None
    return found


def _whole_items(text: str) -> list[JsonValue]:
    """The items of a cut JSON list that are whole."""
    items: list[JsonValue] = []
    at = 1
    while text.startswith("[") and (gap := re.compile(r"[\s,]*(?=\{)").match(text, at)):
        try:
            item, at = json.JSONDecoder().raw_decode(text, gap.end())
        except json.JSONDecodeError:
            break
        items.append(item)
    return items


def read_object(completion: Completion) -> dict[str, JsonValue] | ContentFailure:
    """The answer's one JSON object, or why it cannot be read: cut (but see `_cut`), declined, or not one object."""
    if completion.finish == "length":
        return _cut(completion.text) or TRUNCATED
    if completion.finish == "refused":
        return ContentFailure(reason="refused", detail="the model declined to answer")
    loaded = json_object(completion.text)
    if loaded is None:
        return ContentFailure(reason="not_json", detail="the answer is not one JSON object")
    return loaded


def json_object(text: str) -> dict[str, JsonValue] | None:
    """The one JSON object `text` is, a code fence around it allowed; `None` when it is anything else."""
    try:
        loaded: JsonValue = json.loads(_unfenced(text.strip()))
    except json.JSONDecodeError:
        return None
    return loaded if isinstance(loaded, dict) else None


def _unfenced(text: str) -> str:
    """Removes at most one enclosing Markdown code fence, with an optional `json` tag (§5.2.6)."""
    if not (text.startswith(FENCE) and text.endswith(FENCE) and len(text) >= 2 * len(FENCE)):
        return text
    inner = text[len(FENCE) : -len(FENCE)]
    if inner.startswith("json"):
        inner = inner[len("json") :]
    return inner.strip()

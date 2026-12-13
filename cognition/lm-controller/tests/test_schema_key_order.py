"""#812 (F4): every decision schema ends with `recalls`, in the body sent to the provider.

Strict structured output generates an object's keys in the schema's order. The prompt describes and shows `recalls`
as the last key; with keys after it, luna wrote `"recalls": []`, could not close the object, and padded with JSON
whitespace up to `max_output_tokens` (`finish: length`, then a re-ask). On luna the padded requests replayed as
recorded padded 8 times in 51; with `recalls` last, 0 in 51 (`research-use/evidence/f4-812/`). The orders asserted
here are literals written from that finding, never read from the code under test.
"""

from __future__ import annotations

import json

from mineworld_sdk.wire.ids import ActionTypeId, EntityKey, EventId, JsonValue

from mineworld_cognition.backend.model import Completion, Usage
from mineworld_cognition.backend.openai_compatible import request_body
from mineworld_cognition.config import BackendConfig
from mineworld_cognition.controller.choice import (
    SOCIAL_CHOICE_SCHEMA,
    SocialChoice,
    choice_schema,
    parse_choice,
    with_fill,
)
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import Offer, Place, Situation
from mineworld_cognition.memory.retrieve import MemorySection

FILL: list[tuple[str, str, dict[str, JsonValue]]] = [
    (
        "F1",
        "publish-notice",
        {"type": "object", "additionalProperties": False, "required": [], "properties": {}},
    )
]


def _keys(schema: dict[str, JsonValue]) -> tuple[list[str], list[str]]:
    properties, required = schema["properties"], schema["required"]
    assert isinstance(properties, dict) and isinstance(required, list)
    return list(properties), [str(key) for key in required]


def test_every_schema_ends_with_recalls_and_the_base_schema_is_unchanged() -> None:
    assert _keys(SOCIAL_CHOICE_SCHEMA) == (
        ["act", "to", "words", "offer", "recalls"],
        ["act", "to", "words", "offer", "recalls"],
    )
    walk = ["act", "to", "words", "offer", "place", "amount", "recalls"]
    assert _keys(choice_schema(go=True, amount=False)) == (walk, walk)
    asleep = ["act", "to", "words", "offer", "place", "amount", "minutes", "recalls"]
    assert _keys(choice_schema(go=True, amount=True, sleep=True)) == (asleep, asleep)
    filled = ["act", "to", "words", "offer", "place", "amount", "fill", "recalls"]
    assert _keys(with_fill(choice_schema(go=True, amount=False), FILL)) == (filled, filled)
    ended = choice_schema(go=True, amount=False, end=True)
    assert _keys(ended) == (walk, walk), "CC-b's end act adds no key; recalls stays last"
    end_only = ["act", "to", "words", "offer", "recalls"]
    assert _keys(choice_schema(go=False, amount=False, end=True)) == (end_only, end_only)
    base_filled = ["act", "to", "words", "offer", "fill", "recalls"]
    assert _keys(with_fill(SOCIAL_CHOICE_SCHEMA, FILL)) == (base_filled, base_filled)


def test_the_provider_body_carries_recalls_last() -> None:
    situation = Situation(
        me="Alice",
        place="Cafe",
        at=4112,
        present=(),
        talk_to=(),
        offers=(
            Offer(
                number=1, action_type=ActionTypeId("order"), target_label=None, position=0, up_to=3
            ),
        ),
        places=(Place(label="High Street", entity="5000000001"),),  # type: ignore[arg-type]
        sleep_offered=True,
    )
    trigger = Trigger(event=EventId("77"), kind="upcoming", speaker=None, words="")
    request = build_request(
        EntityKey("alice"), Persona(), situation, MemorySection(lines=()), trigger, ()
    )
    config = BackendConfig.model_validate(
        {
            "kind": "openai-compatible",
            "base_url": "http://127.0.0.1:9/v1",
            "model": "m",
            "structured_output": "json_schema",
        }
    )
    sent = json.loads(json.dumps(request_body(config, request)))
    schema = sent["response_format"]["json_schema"]["schema"]
    assert list(schema["properties"])[-1] == "recalls"
    assert schema["required"][-1] == "recalls"


def test_an_answer_in_the_new_order_parses_as_before() -> None:
    text = '{"act":"go","to":null,"words":"","offer":null,"place":"High Street","amount":null,"recalls":[]}'
    parsed = parse_choice(
        Completion(
            text=text,
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )
    assert isinstance(parsed, SocialChoice) and parsed.act == "go" and parsed.place == "High Street"

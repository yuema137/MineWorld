"""What I am told of my own state, read as presence discloses it (`ARC-419`). The payload literal has the shape
`systems/presence/tests/own_state.rs` pins for the Rust writer. Its sentences are of packs that exist nowhere else."""

from __future__ import annotations

from typing import Any

from mineworld_sdk import own_state
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, JsonValue

ME, OTHER = "101", "102"
TIDE: JsonValue = {
    "words": {
        "text": "The tide leaves me {0}.",
        "refs": [{"amount": {"value": 90, "unit": "fathom"}}],
        "rule": None,
    }
}
NETS: JsonValue = {
    "words": {"text": "Talking to them scares the fish.", "refs": [], "rule": None},
    "about": [OTHER, "103"],
}


def _observation(records: dict[str, JsonValue]) -> Observation:
    def entity(who: str, payload: JsonValue) -> dict[str, Any]:
        record = {
            "entity": who,
            "component_type": "own-state",
            "schema_version": 1,
            "payload": payload,
        }
        return {
            "id": who,
            "entity_type": "person",
            "location": None,
            "tags": [],
            "components": [record],
        }

    return Observation.model_validate(
        {
            "observer": ME,
            "at": 0,
            "self_location": None,
            "entities": [entity(who, payload) for who, payload in records.items()],
            "relations": [],
            "events": [],
            "affordances": [],
        }
    )


def test_my_lines_are_read_in_order_with_whom_they_are_about() -> None:
    tide, nets = own_state.of(_observation({ME: [TIDE, NETS]}))
    assert (tide.words.text, tide.about) == ("The tide leaves me {0}.", ())
    assert len(tide.words.refs) == 1
    assert (nets.words.text, nets.about) == (
        "Talking to them scares the fish.",
        (EntityId(OTHER), EntityId("103")),
    )


def test_what_is_told_about_somebody_else_is_not_mine_and_none_is_none() -> None:
    assert own_state.of(_observation({OTHER: [TIDE]})) == ()
    assert own_state.of(_observation({ME: []})) == ()


def test_an_entry_that_is_not_one_is_skipped_and_the_rest_is_read() -> None:
    assert isinstance(NETS, dict)
    odd: JsonValue = [
        "a word",
        {"words": "bare text"},
        {"about": [OTHER]},
        {**NETS, "about": "102"},
        {**NETS, "about": [102]},
        TIDE,
    ]
    assert [line.words.text for line in own_state.read(odd)] == ["The tide leaves me {0}."]
    assert own_state.read({"lines": [TIDE]}) == ()

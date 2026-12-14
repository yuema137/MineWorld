"""FR-1 A-1 (`pr-fr-worded-facts.md` §8): Bob's fine, remembered in words.

The facts are the production ones of session `x-t3-resp-on-s201` (`facts.tsv.gz` rows 2134-2136, Bob = entity 11,
his employer = Organization 48, Station Hall = place 4; Bob's consult at Day 1 13:40), with the wordings the owning
packs give them since FR-1 added by hand, as `systems/employment/src/wording.rs` and `systems/economy/src/wording.rs`
write them; the expected lines are written by hand from the payloads (test rules §25), never captured.
"""

from __future__ import annotations

import re

from memory_fixtures import INSTANCE, fact, seat_view
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, JsonValue

from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import StoreIdentity
from mineworld_cognition.memory.retrieve import RecallQuery, retrieve

BOB = EntityId("11")
EMPLOYER = EntityId("48")
STATION_HALL = EntityId("4")
AT = 41_521
"""Day 1 11:32:01, the instant of all three facts."""


def _person(entity: EntityId) -> JsonValue:
    return {"entity": str(entity), "entity_type": "person"}


def _org(entity: EntityId) -> JsonValue:
    return {"entity": str(entity), "entity_type": "organization"}


def _worded(event: PerceivedEvent, wording: JsonValue) -> PerceivedEvent:
    return PerceivedEvent.model_validate({**event.model_dump(mode="json"), "wording": wording})


def bobs_fine() -> list[PerceivedEvent]:
    late = fact(
        2134,
        AT,
        "late-for-shift",
        {
            "employee": _person(BOB),
            "employer": _org(EMPLOYER),
            "shift": 39_600,
            "late_by": 1921,
            "count": 1,
            "level": "notice",
            "absent": False,
        },
        subjects=[BOB],
        participants=[BOB],
        place=None,
    )
    deduction = fact(
        2135,
        AT,
        "wage-deduction-due",
        {
            "employee": _person(BOB),
            "employer": _org(EMPLOYER),
            "amount": 165,
            "shift": 39_600,
            "late_by": 1921,
            "rule": "lateness-fines",
        },
        subjects=[BOB, EMPLOYER],
        participants=[BOB, EMPLOYER],
        place=None,
    )
    transfer = fact(
        2136,
        AT,
        "money-transferred",
        {"from": str(BOB), "to": str(EMPLOYER), "amount": 165},
        subjects=[BOB, EMPLOYER],
        participants=[BOB, EMPLOYER],
        place=None,
    )
    return [
        _worded(
            late,
            {
                "text": "I was {0} late for my shift at {1}.",
                "refs": [{"duration": 1921}, {"entity": {"id": "4", "as": "place"}}],
            },
        ),
        _worded(
            deduction,
            {
                "text": "My employer deducted {0} from my pay for being {1} late for my shift on {2}.",
                "refs": [
                    {"amount": {"value": 165, "unit": "money"}},
                    {"duration": 1921},
                    {"instant": 39_600},
                ],
                "rule": {"provision": "lateness-fines", "title": "Fines for lateness"},
            },
        ),
        _worded(
            transfer,
            {"text": "I paid {0}.", "refs": [{"amount": {"value": 165, "unit": "money"}}]},
        ),
    ]


def test_bobs_fine_is_remembered_in_words_with_no_someone_or_somewhere() -> None:
    identity = StoreIdentity(
        world_instance=INSTANCE,
        seat=EntityKey("bob"),
        self_entity=BOB,
    )
    with seat_view(identity) as store:
        names = NameBook.load(store)
        names.learn(STATION_HALL, "Station Hall")
        names.learn_unit("money", "$", 2)
        ingest(store, bobs_fine(), EventId("2136"))
        section = retrieve(store, RecallQuery(at=49_201))
        text = section.render()
    expected = [
        "Day 1 11:32: I paid $1.65.",
        "Day 1 11:32: My employer deducted $1.65 from my pay for being 33 minutes late for my shift on "
        "Day 1 11:00 (Fines for lateness).",
        "Day 1 11:32: I was 33 minutes late for my shift at Station Hall.",
    ]
    # The section's own citation suffix (`[#2136]`) is the recall interface, not the line.
    lines = [re.sub(r" \[#[0-9,#]+\]$", "", line) for line in text.splitlines()]
    assert all(line in lines for line in expected), text
    found = [lines.index(line) for line in expected]
    # Newest first, as the section lists one instant's facts (event id descending): see §15 discovery D-6.
    assert found == sorted(found) and found[-1] - found[0] == 2, text
    for line in expected:
        assert "someone" not in line and "somewhere" not in line
    for generic in ("wage-deduction-due", "late-for-shift", "money-transferred"):
        assert generic not in text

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


def _because_of(event: PerceivedEvent, cause: str) -> PerceivedEvent:
    """`event` as a pack's reaction to the fact `cause`, which is how the kernel states it."""
    return PerceivedEvent.model_validate(
        {**event.model_dump(mode="json"), "caused_by": {"event": cause}}
    )


def _worded(event: PerceivedEvent, wording: JsonValue) -> PerceivedEvent:
    return PerceivedEvent.model_validate({**event.model_dump(mode="json"), "wording": wording})


def bobs_fine() -> list[PerceivedEvent]:
    """Three facts and no action: each is a reaction to the one before it, as the session recorded their causes. So
    they are not one act, and the payment keeps a line of its own."""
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
            _because_of(late, "2133"),
            {
                "text": "I was {0} late for my shift at {1}.",
                "refs": [{"duration": 1921}, {"entity": {"id": "4", "as": "place"}}],
            },
        ),
        _worded(
            _because_of(deduction, "2134"),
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
            _because_of(transfer, "2135"),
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


def test_a4_the_buy_offer_says_which_kind_and_for_how_much() -> None:
    """A-4 (G-28): at Station Hall's newsstand the `buy` offer reads `buy one newspaper for $2.00 here`, the kind
    named from the place's `item-catalogue` and the amount from economy's `units` record (both disclosed)."""
    from mineworld_sdk.wire.contract import Observation

    from mineworld_cognition.controller.situation import Situation

    newspaper = {"entity": "60", "entity_type": "item"}
    observation = Observation.model_validate(
        {
            "observer": str(BOB),
            "at": 49_201,
            "self_location": None,
            "entities": [
                {
                    "id": str(BOB),
                    "entity_type": "person",
                    "location": None,
                    "tags": [],
                    "components": [
                        {
                            "component_type": "units",
                            "schema_version": 1,
                            "entity": str(BOB),
                            "payload": {"units": [{"unit": "money", "symbol": "$", "scale": 2}]},
                        }
                    ],
                },
                {
                    "id": str(STATION_HALL),
                    "entity_type": "place",
                    "location": None,
                    "tags": [],
                    "components": [
                        {
                            "component_type": "item-catalogue",
                            "schema_version": 1,
                            "entity": str(STATION_HALL),
                            "payload": {"kinds": [{"item": newspaper, "name": "newspaper"}]},
                        }
                    ],
                },
            ],
            "relations": [],
            "events": [],
            "affordances": [
                {
                    "action_type": "buy",
                    "target": None,
                    "available": True,
                    "unavailable_reason": None,
                    "requirement": {
                        "place": "any",
                        "within_range": None,
                        "requires_line_of_access": False,
                        "requires_target_available": False,
                    },
                    "payload": {"item": newspaper, "price": 200},
                    "wording": {
                        "text": "buy one {0} for {1} here",
                        "refs": [{"kind": "60"}, {"amount": {"value": 200, "unit": "money"}}],
                    },
                }
            ],
        }
    )
    identity = StoreIdentity(world_instance=INSTANCE, seat=EntityKey("bob"), self_entity=BOB)
    with seat_view(identity) as store:
        situation = Situation.of(observation, NameBook.load(store))
    assert [offer.wording for offer in situation.offers] == ["buy one newspaper for $2.00 here"]


def test_a_remembered_staff_notice_keeps_its_cap() -> None:
    # N2 (`_reviews/861-20261214.md`; ledger §15.11): Gate session 2 remembered the staff notice cut at 160 bytes,
    # `… costs $0.05 for each started minu…`, without its cap. The line budget now holds an owner's wording, so the
    # rule is remembered whole. The text is the one employment and notices write (`terms.rs`, `notices/wording.rs`).
    identity = StoreIdentity(world_instance=INSTANCE, seat=EntityKey("bob"), self_entity=BOB)
    notice = fact(
        900,
        34_200,
        "notice-published",
        {"topic": "staff.rules"},
        subjects=[EMPLOYER],
        participants=[],
        place=None,
    )
    worded = _worded(
        notice,
        {
            "text": 'Posted on staff.rules: My employer\'s rule: while "Fines for lateness" is in force, a shift '
            "started more than {2} late costs {0} for each started minute after that, or for every minute of a missed "
            "shift, at most {1} a shift.",
            "refs": [
                {"amount": {"value": 5, "unit": "money"}},
                {"amount": {"value": 300, "unit": "money"}},
                {"duration": 300},
            ],
        },
    )
    with seat_view(identity) as store:
        names = NameBook.load(store)
        names.learn_unit("money", "$", 2)
        ingest(store, [worded], EventId("900"))
        text = retrieve(store, RecallQuery(at=49_201)).render()
    expected = (
        'Day 1 09:30: Posted on staff.rules: My employer\'s rule: while "Fines for lateness" is in force, a shift '
        "started more than 5 minutes late costs $0.05 for each started minute after that, or for every minute of a "
        "missed shift, at most $3.00 a shift."
    )
    lines = [re.sub(r" \[#[0-9,#]+\]$", "", line) for line in text.splitlines()]
    assert expected in lines, text

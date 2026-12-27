"""#941: one act is one memory line. A purchase is three facts; the first sentence says all the others say.

The wordings are the texts `systems/economy/src/wording.rs` and `systems/inventory/src/wording.rs` write.
"""

from __future__ import annotations

from collections.abc import Sequence
from typing import Any

import pytest
from memory_fixtures import ALICE, BOB, CAFE, CAROL, HOUR, fact, open_view, rows
from mineworld_sdk.wire.contract import PerceivedEvent, Wording
from mineworld_sdk.wire.ids import EntityId, EventId

from mineworld_cognition.memory import RecallQuery, retrieve
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import event_key

MARKET = EntityId("6000000001")
BREAD = {"kind": "3000000001"}
SOUP = {"kind": "3000000002"}
PRICE = {"amount": {"value": 267, "unit": "money"}}
TIP = {"amount": {"value": 100, "unit": "money"}}
AT_CAFE = {"entity": {"id": CAFE, "as": "place"}}
NOON = 12 * HOUR


def person(who: EntityId) -> dict[str, Any]:
    return {"entity": {"id": who, "as": "person"}}


def told(
    event: int,
    kind: str,
    text: str,
    refs: Sequence[dict[str, Any]],
    *,
    act: str | None = "7",
    parties: tuple[EntityId, ...] = (ALICE, MARKET),
    rule: dict[str, str] | None = None,
) -> PerceivedEvent:
    """A worded fact of the act `act`; `None` for one no action caused."""
    bare = fact(
        event,
        NOON,
        kind,
        {},
        subjects=list(parties),
        participants=list(parties),
        place=None,
        decision=act,
    )
    wording: dict[str, Any] = {"text": text, "refs": list(refs)}
    if rule is not None:
        wording["rule"] = rule
    return bare.model_copy(update={"wording": Wording.model_validate(wording)})


BOUGHT = told(10, "sold", "I bought {0} for {1} at {2}.", [BREAD, PRICE, AT_CAFE])
PAID = told(11, "money-transferred", "I paid {0}.", [PRICE])
HANDED = told(12, "items-transferred", "I was handed {0}.", [BREAD])


def remembered(facts: Sequence[PerceivedEvent], *, one_by_one: bool = False) -> SeatView:
    view = open_view()
    with view.transaction():
        names = NameBook.load(view)
        for entity, name in ((CAFE, "The Daily Bean"), (BOB, "Bob"), (CAROL, "Carol")):
            names.learn(entity, name, None)
    for frame in [[each] for each in facts] if one_by_one else [list(facts)]:
        ingest(view, frame, frame[-1].id)
    return view


def lines(view: SeatView) -> list[str]:
    """The kinds of fact the memory section shows, oldest first."""
    shown = [line for line in retrieve(view, RecallQuery(at=NOON + 60)).lines if line.level == "L0"]
    held = {str(row["event_id"]): str(row["kind"]) for row in rows(view.dump(), "l0")}
    return [held[line.citation.ranges[0].first] for line in reversed(shown)]


def test_a_purchase_is_one_line_and_every_fact_of_it_stays_held() -> None:
    view = remembered([BOUGHT, PAID, HANDED])
    assert lines(view) == ["sold"]
    kept = {str(row["event_id"]): row["salience"] for row in rows(view.dump(), "l0")}
    assert kept == {"10": "notable", "11": "ambient", "12": "ambient"}
    assert all(view.holds(event_key(each.id)) for each in (BOUGHT, PAID, HANDED))


def test_somebody_who_only_saw_it_has_one_line_too() -> None:
    parties = (BOB, MARKET)
    saw = told(
        10,
        "sold",
        "{0} bought {1} for {2} at {3}.",
        [person(BOB), BREAD, PRICE, AT_CAFE],
        parties=parties,
    )
    paid = told(11, "money-transferred", "{0} paid {1}.", [person(BOB), PRICE], parties=parties)
    assert lines(remembered([saw, paid])) == ["sold"]


def test_a_day_counts_the_purchase_once() -> None:
    """Bought from Bob, one purchase is one exchange with him and one moment of the day."""
    parties = (ALICE, BOB)
    facts = [
        told(
            10,
            "sold",
            "I bought {0} for {1} from {2}.",
            [BREAD, PRICE, person(BOB)],
            parties=parties,
        ),
        told(11, "money-transferred", "I paid {0} to {1}.", [PRICE, person(BOB)], parties=parties),
        told(12, "items-transferred", "{0} handed me {1}.", [person(BOB), BREAD], parties=parties),
    ]
    later = told(20, "sold", "I bought {0}.", [SOUP], act="9").model_copy(
        update={"at": NOON + 7200}
    )
    view = remembered([*facts, later])
    [bob] = [row for row in rows(view.dump(), "stable") if str(row["entity"]) == BOB]
    assert bob["exchanges"] == 1
    first = rows(view.dump(), "episodes")[0]
    assert "1 notable moment, " in str(first["text"])


@pytest.mark.parametrize(
    ("second", "why"),
    [
        (told(11, "paid", "I paid {0}.", [PRICE], act="8"), "another act"),
        (told(11, "paid", "I paid {0}.", [PRICE], act=None), "no act"),
        (told(11, "paid", "I paid {0}.", [TIP]), "another amount"),
        (told(11, "handed", "I was handed {0}.", [SOUP]), "another kind of item"),
        (told(11, "handed", "{0} handed me {1}.", [person(CAROL), BREAD]), "who gave it"),
        (told(11, "handed", "I was handed {0}.", [BREAD], parties=(ALICE, BOB)), "other parties"),
        (told(11, "handed", "I was handed 3 {0}.", [BREAD]), "how many"),
        (told(11, "wrote", "On {0} it said «fresh today».", [BREAD]), "quoted words"),
        (told(11, "fell-ill", "I fell ill.", []), "no reference"),
        (
            told(11, "fined", "I paid {0}.", [PRICE], rule={"provision": "late", "title": "Fines"}),
            "a rule",
        ),
        (PAID.model_copy(update={"wording": None}), "no wording"),
    ],
    ids=lambda value: value if isinstance(value, str) else "",
)
def test_a_line_that_says_anything_more_stays(second: PerceivedEvent, why: str) -> None:
    assert lines(remembered([BOUGHT, second])) == ["sold", second.event_type], why


def test_a_second_purchase_in_one_act_is_never_hidden() -> None:
    """Nor is its payment, though the first one's was."""
    again = BOUGHT.model_copy(update={"id": EventId("13")})
    paid = PAID.model_copy(update={"id": EventId("14")})
    assert lines(remembered([BOUGHT, PAID, HANDED, again, paid])) == [
        "sold",
        "sold",
        "money-transferred",
    ]


def test_a_repeat_is_known_after_another_new_line_of_the_act() -> None:
    tip = told(11, "tipped", "I added {0}.", [TIP])
    assert lines(remembered([BOUGHT, tip, HANDED])) == ["sold", "tipped"]


def test_a_repeat_is_worth_what_an_ambient_record_is() -> None:
    worth = {
        str(row["event_id"]): row["importance"]
        for row in rows(remembered([BOUGHT, PAID]).dump(), "l0")
    }
    assert worth["11"] == 50 and int(str(worth["10"])) > 50


def test_a_fuller_sentence_after_a_shorter_one_leaves_both() -> None:
    first = PAID.model_copy(update={"id": EventId("9")})
    assert lines(remembered([first, BOUGHT])) == ["money-transferred", "sold"]


def test_what_is_remembered_does_not_depend_on_the_frames() -> None:
    facts = [BOUGHT, PAID, HANDED]
    assert remembered(facts).dump() == remembered(facts, one_by_one=True).dump()

"""AP4-4 (a) to (c), (e): what a perceived fact becomes in memory, and that an unknown pack is remembered."""

from __future__ import annotations

from dataclasses import replace

from ac10_harness import unlabelled_digits
from memory_fixtures import (
    ALICE,
    BOB,
    CAFE,
    CAROL,
    DEV,
    PARK,
    arrived,
    conversation_ended,
    entered,
    fact,
    named,
    names_of_everyone,
    relationship_changed,
    rows,
    seat_view,
    spoke,
)
from mineworld_sdk.wire.contract import Observation, PerceivedEvent, ProcessCause
from mineworld_sdk.wire.ids import EntityId, EventId, JsonValue, ProcessId

from mineworld_cognition.controller.attributes import SelfAttributes
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.memory.ingest import IngestReport, ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import RecallQuery, retrieve


def _rows(dump: bytes, table: str) -> list[dict[str, object]]:
    return rows(dump, table)


def _gists(facts: list[PerceivedEvent]) -> tuple[dict[str, str], IngestReport]:
    with seat_view() as store:
        ingest(store, names_of_everyone(), EventId("4"))
        report = ingest(store, facts, facts[-1].id)
        return {str(r["event_id"]): str(r["gist"]) for r in _rows(store.dump(), "l0")}, report


def test_speech_renders_as_heard_said_and_overheard() -> None:
    # AP4-4 (a): names come from the `named` facts ingested first.
    gists, report = _gists(
        [
            spoke(10, 100, BOB, ALICE, "Hello.", CAFE),
            spoke(11, 101, ALICE, BOB, "Hi, Bob.", CAFE),
            spoke(12, 102, BOB, CAROL, "Coffee?", CAFE),
            spoke(13, 103, EntityId("7999999999"), ALICE, "Who am I?", CAFE),
        ]
    )
    assert gists["10"] == "Bob Achterberg said to me: «Hello.»"
    assert gists["11"] == "I said to Bob Achterberg: «Hi, Bob.»"
    assert gists["12"] == "Bob Achterberg said to Carol Mensah: «Coffee?»"
    assert gists["13"] == "someone said to me: «Who am I?»"
    assert gists["1"] == "I am called Alice Moreau"
    assert gists["2"] == "I learned the name Bob Achterberg"
    assert report.decode_fallbacks == 0


def test_a_conversations_end_is_remembered_with_its_extent_from_each_side() -> None:
    # action-duration D-AD-1: not the generic "conversation-ended at …, with me" line.
    day_one_noon = 12 * 3600
    gists, report = _gists(
        [
            conversation_ended(
                10, day_one_noon + 601, BOB, ALICE, CAFE, day_one_noon, day_one_noon + 300, 4
            ),
            conversation_ended(
                11, day_one_noon + 602, ALICE, BOB, CAFE, day_one_noon, day_one_noon + 60, 1
            ),
            conversation_ended(12, 90_000, BOB, CAROL, CAFE, 86_000, 87_000, 2),
        ]
    )
    assert gists["10"] == "I talked with Bob Achterberg, Day 1, 12:00\N{EN DASH}12:05 (4 exchanges)"
    assert gists["11"] == "I talked with Bob Achterberg, Day 1, 12:00\N{EN DASH}12:01 (1 exchange)"
    assert (
        gists["12"]
        == "Bob Achterberg talked with Carol Mensah, Day 1 23:53 to Day 2 00:10 (2 exchanges)"
    )
    assert report.decode_fallbacks == 0
    # AP4-4 (d): every number stands in a labelled field, so no entity id can hide in the line.
    assert [unlabelled_digits(gists[key]) for key in ("10", "11", "12")] == [None, None, None]


def test_how_a_conversation_ended_is_remembered_as_the_fact_states_it() -> None:
    # pr-conversation-closings C2: a farewell, by the one who took leave (#1005), a length closing, a silence, a line begun
    # anew; the schema-1 fact above has no `how` and reads as before.
    noon = 12 * 3600
    gists, report = _gists(
        [
            conversation_ended(
                20, noon + 301, BOB, ALICE, CAFE, noon, noon + 300, 4, farewell_by=ALICE
            ),
            conversation_ended(
                21, noon + 301, ALICE, BOB, CAFE, noon, noon + 300, 4, farewell_by=BOB
            ),
            conversation_ended(
                22, noon + 3180, ALICE, BOB, CAFE, noon, noon + 3150, 106, how="length"
            ),
            conversation_ended(
                23, noon + 601, BOB, ALICE, CAFE, noon, noon + 300, 4, how="silence"
            ),
            conversation_ended(24, noon + 60, BOB, ALICE, CAFE, noon, noon, 1, how="begun-anew"),
            conversation_ended(
                25, noon + 301, BOB, CAROL, CAFE, noon, noon + 300, 2, farewell_by=CAROL
            ),
            conversation_ended(
                26, noon + 3180, BOB, CAROL, CAFE, noon, noon + 3150, 9, how="length"
            ),
        ]
    )
    extent = "Day 1, 12:00\N{EN DASH}12:05 (4 exchanges)"
    assert gists["20"] == f"I talked with Bob Achterberg, {extent}; I took leave"
    assert gists["21"] == f"I talked with Bob Achterberg, {extent}; Bob Achterberg took leave"
    assert gists["22"] == (
        "I talked with Bob Achterberg, Day 1, 12:00\N{EN DASH}12:52 (106 exchanges);"
        " we talked until we had to stop"
    )
    assert gists["23"] == f"I talked with Bob Achterberg, {extent}"
    assert gists["24"] == "I talked with Bob Achterberg, Day 1, 12:00\N{EN DASH}12:00 (1 exchange)"
    assert gists["25"] == (
        "Bob Achterberg talked with Carol Mensah, Day 1, 12:00\N{EN DASH}12:05 (2 exchanges);"
        " Carol Mensah took leave"
    )
    assert gists["26"].endswith("; they talked until they had to stop")
    assert report.decode_fallbacks == 0
    assert all(unlabelled_digits(gists[key]) is None for key in gists)


def test_being_ignored_and_being_left_are_remembered_as_the_fact_states_them() -> None:
    # pr-mc1-conversation-world D-MC1-1, D-MC1-2 (schema 3): what happened, by whom, and nothing about why.
    noon = 12 * 3600
    ends = [
        ("30", BOB, 306, {"unanswered": (ALICE, BOB)}, "Bob Achterberg did not answer me"),
        ("31", BOB, 306, {"unanswered": (BOB, ALICE)}, "I did not answer Bob Achterberg"),
        ("32", BOB, 3, {"left": (BOB, True)}, "Bob Achterberg walked away while I was talking"),
        ("33", BOB, 9, {"left": (BOB, True)}, "Bob Achterberg left without answering me"),
        ("34", BOB, 9, {"left": (BOB, False)}, "Bob Achterberg left"),
        ("35", BOB, 3, {"left": (ALICE, True)}, "I walked away while Bob Achterberg was talking"),
        ("36", BOB, 9, {"left": (ALICE, False)}, "I left"),
    ]
    gists, report = _gists(
        [
            conversation_ended(
                int(event), noon + after, ALICE, other, CAFE, noon, noon + 5, 2, **how
            )
            for event, other, after, how, _ in ends
        ]
    )
    for event, _, _, _, words in ends:
        assert gists[event].endswith(f"(2 exchanges); {words}"), gists[event]
    assert report.decode_fallbacks == 0


def test_quoted_words_cannot_close_the_quote_or_break_the_line() -> None:
    # AP4-4 (b).
    gists, _ = _gists([spoke(10, 100, BOB, ALICE, "a » b « c\nd", CAFE)])
    assert gists["10"] == 'Bob Achterberg said to me: «a " b " c d»'


def test_presence_of_others_is_ambient_and_mine_is_notable() -> None:
    with seat_view() as store:
        ingest(store, names_of_everyone(), EventId("4"))
        ingest(
            store,
            [arrived(10, 100, BOB, CAFE), entered(11, 101, ALICE, CAROL, CAFE)],
            EventId("11"),
        )
        held = {str(r["event_id"]): r for r in _rows(store.dump(), "l0")}
    assert (held["10"]["gist"], held["10"]["salience"]) == ("Bob Achterberg arrived", "ambient")
    assert (held["11"]["gist"], held["11"]["salience"], held["11"]["mine"]) == (
        "I went to somewhere",
        "notable",
        1,
    )


def _stride(event: int, at: int, place: EntityId) -> PerceivedEvent:
    """Where a step of a walk took me: movement states one `arrived` a stride."""
    walk = ProcessCause(process=ProcessId("46"))
    return arrived(event, at, ALICE, place).model_copy(update={"caused_by": walk})


def test_a_walk_across_a_place_is_one_line_and_not_one_for_each_stride() -> None:
    # Entering is `person-entered-place`, stated once; where I stood at the start has no such fact.
    with seat_view() as store:
        ingest(store, names_of_everyone(), EventId("4"))
        walk = [_stride(12 + n, 101 + n, PARK) for n in range(16)]
        facts = [
            arrived(5, 0, ALICE, CAFE),
            _stride(10, 100, PARK),
            entered(11, 100, ALICE, CAFE, PARK),
            *walk,
        ]
        ingest(store, facts, EventId("27"))
        page = retrieve(store, RecallQuery(at=200, counterparts=(), words=""))
        held = [r for r in _rows(store.dump(), "l0") if int(str(r["event_id"])) >= 5]
    assert [(str(r["event_id"]), str(r["gist"])) for r in held if r["salience"] == "notable"] == [
        ("5", "I was at somewhere"),
        ("11", "I went to somewhere"),
    ]
    assert len(held) == len(facts), "every fact is still held and citable"
    day = [line.render() for line in page.lines if line.level == "L0"]
    assert sum("I went to somewhere" in line for line in day) == 1, day
    assert not any("arrived" in line for line in day), day


def test_how_the_world_stood_when_it_began_is_no_line_of_my_day() -> None:
    # Facts of the beginning nobody has words for (the street's shape, my own starting stock) and the names already known
    # then. The same kind of fact in play is a moment, and so is one of the beginning its pack worded: I was hired.
    def made(event: int, kind: str, who: list[EntityId], *, genesis: bool) -> PerceivedEvent:
        subjects = who or [CAFE]
        return fact(
            event, 100, kind, None, subjects=subjects, participants=who, place=CAFE, genesis=genesis
        )

    hired = made(14, "hired", [ALICE], genesis=True).model_dump(mode="json")
    hired["wording"] = {"text": "I work at the café.", "refs": []}
    renamed = named(15, DEV, "Dev R.").model_dump(mode="json") | {"caused_by": {"process": "1"}}
    facts = [
        made(10, "place-shaped", [], genesis=True),
        made(11, "stocked", [ALICE], genesis=True),
        named(12, DEV, "Dev Raman"),
        made(13, "place-shaped", [], genesis=False),
        PerceivedEvent.model_validate(hired),
        PerceivedEvent.model_validate(renamed),
        spoke(16, 160, DEV, ALICE, "Morning.", CAFE),
    ]
    with seat_view() as store:
        ingest(store, facts, EventId("16"))
        page = retrieve(store, RecallQuery(at=200, counterparts=(), words=""))
        rows = _rows(store.dump(), "l0")
    held = {str(row["event_id"]): (row["salience"], row["importance"]) for row in rows}
    ambient = ("ambient", 50)
    assert [held[n] for n in ("10", "11", "12")] == [ambient] * 3, "held and citable"
    assert (held["13"], held["14"]) == (("notable", 300), ("notable", 500))
    shown = [line.render() for line in page.lines if line.level == "L0"]
    assert sum("place-shaped" in line for line in shown) == 1, shown
    assert not any("stocked" in line or "Dev Raman" in line for line in shown), shown
    assert sum("I work at the café." in line for line in shown) == 1, shown
    assert sum("I learned the name Dev R." in line for line in shown) == 1, shown
    assert any("Dev R" in line and "Morning." in line for line in shown), "the name is still taught"


def test_what_nobody_did_and_no_pack_words_is_no_line_of_my_day() -> None:
    # In play, a fact without words is a moment only where somebody's act stated it. What a process or another fact
    # stated is a line once its pack words it: a step aside is not, the rain is.
    def made(event: int, kind: str, cause: JsonValue, text: str | None = None) -> PerceivedEvent:
        base = fact(event, 100, kind, None, subjects=[BOB], participants=[BOB, ALICE], place=CAFE)
        wire = base.model_dump(mode="json") | {"caused_by": cause}
        if text is not None:
            wire["wording"] = {"text": text, "refs": []}
        return PerceivedEvent.model_validate(wire)

    facts = [
        made(10, "stepped-aside", {"event": "9"}),
        made(11, "light-changed", {"process": "3"}),
        made(12, "weather-turned", {"process": "3"}, "It was raining."),
        made(13, "danced", {"action": "7"}),
    ]
    with seat_view() as store:
        ingest(store, facts, EventId("13"))
        page = retrieve(store, RecallQuery(at=200, counterparts=(), words=""))
        rows = _rows(store.dump(), "l0")
    held = {str(row["event_id"]): (row["salience"], row["importance"]) for row in rows}
    assert held["10"] == held["11"] == ("ambient", 50), "held and citable"
    assert held["12"] == held["13"] == ("notable", 500)
    shown = [line.render() for line in page.lines if line.level == "L0"]
    assert len(shown) == 2 and "danced at" in shown[0] and "It was raining." in shown[1], shown


def test_an_event_type_no_code_knows_is_remembered_generically() -> None:
    # AP4-4 (c), I-9: a `fished` fact from a pack this code has never seen is ingested, rendered,
    # covered by an episode and citable; no exception and no fallback warning. Its mutation raises on
    # an unknown type.
    fished = fact(
        10,
        100,
        "fished",
        {"catch": "trout", "rod": {"entity": "123", "entity_type": "item"}},
        subjects=[BOB],
        participants=[BOB, DEV],
        place=CAFE,
    )
    with seat_view() as store:
        ingest(store, names_of_everyone(), EventId("4"))
        report = ingest(store, [fished, spoke(11, 4000, BOB, ALICE, "later", CAFE)], EventId("11"))
        dump = store.dump()
    (row,) = [r for r in _rows(dump, "l0") if r["event_id"] == 10]
    assert row["gist"] == "fished at somewhere, with Bob Achterberg, Dev Raman"
    assert row["salience"] == "notable"
    assert report.decode_fallbacks == 0
    episodes = [r for r in _rows(dump, "episodes") if r["closed"] == 1]
    assert any(int(str(e["first_key"])) <= 10 <= int(str(e["last_key"])) for e in episodes)


def test_a_payload_a_plugin_cannot_decode_falls_back_and_is_counted() -> None:
    # AP4-4 (e): a `spoke` without its utterance.
    broken = fact(
        10,
        100,
        "spoke",
        {"speaker": {"entity": BOB, "entity_type": "person"}},
        subjects=[ALICE],
        participants=[BOB, ALICE],
        place=CAFE,
    )
    gists, report = _gists([broken])
    assert gists["10"] == "spoke at somewhere, with me and Bob Achterberg"
    assert report.decode_fallbacks == 1


def test_a_change_of_my_level_is_rendered_from_my_side() -> None:
    gists, _ = _gists(
        [
            relationship_changed(10, 100, ALICE, BOB, "acquaintance", "friendly", CAFE),
            relationship_changed(11, 100, BOB, ALICE, "acquaintance", "friendly", CAFE),
        ]
    )
    assert gists["10"] == "I now feel friendly towards Bob Achterberg"
    assert gists["11"] == "Bob Achterberg now feels friendly towards me"


def test_an_appearance_is_never_remembered_as_a_name() -> None:
    # X-4 (ARC-91, AS26a-9): a look is a key a client draws. Memory never states it, and never learns a
    # name from it: the slug appears in no gist, and a stranger's look does not name them.
    stranger = EntityId("7999999999")
    bob_looks = fact(
        10,
        100,
        "appeared",
        {"person": {"entity": BOB, "entity_type": "person"}, "look": "bob-achterberg"},
        subjects=[BOB],
        participants=[BOB],
        place=None,
    )
    stranger_looks = fact(
        11,
        101,
        "appeared",
        {"person": {"entity": stranger, "entity_type": "person"}, "look": "stranger-look"},
        subjects=[stranger],
        participants=[stranger],
        place=None,
    )
    with seat_view() as store:
        ingest(store, names_of_everyone(), EventId("4"))
        report = ingest(store, [bob_looks, stranger_looks], EventId("11"))
        dump = store.dump()
    gists = {str(r["event_id"]): str(r["gist"]) for r in _rows(dump, "l0")}
    assert gists["10"] == "appeared at somewhere, with Bob Achterberg"
    assert "someone" in gists["11"]
    assert not any("bob-achterberg" in gist or "stranger-look" in gist for gist in gists.values())
    names = _rows(dump, "names")
    assert {str(row["entity"]) for row in names} == {str(ALICE), str(BOB), str(CAROL), str(DEV)}
    assert len(names) == 4
    assert report.decode_fallbacks == 0


def test_perceived_traits_are_never_a_memory_record_and_a_trait_change_is_generic() -> None:
    # AC-f-11 (S30-f, F-S30f-5; I-S30-9): attributes reach memory only as perceived facts. A hundred
    # observations of Alice's `traits` add no record; a `trait-changed` fact renders generically and is citable.
    block = {
        "schema": 3,
        "entries": [
            {
                "attribute": "test.mood",
                "kind": "category",
                "label": "Mood",
                "facets": ["observed", "prompt"],
                "rank": 10,
                "text": "cheerful",
            }
        ],
    }
    traits = {"entity": ALICE, "component_type": "traits", "schema_version": 1, "payload": block}
    with seat_view() as store:
        ingest(store, names_of_everyone(), EventId("4"))
        before = _rows(store.dump(), "l0")
        for at in range(100):
            observation = Observation.model_validate(
                {
                    "observer": ALICE,
                    "at": 4000 + at,
                    "self_location": None,
                    "entities": [
                        {
                            "id": ALICE,
                            "entity_type": "person",
                            "location": None,
                            "tags": [],
                            "components": [traits],
                        }
                    ],
                    "relations": [],
                    "events": [],
                    "affordances": [],
                }
            )
            assert SelfAttributes.of(observation).about == "cheerful"
            Situation.of(observation, NameBook.load(store))
        assert _rows(store.dump(), "l0") == before
        changed = fact(
            10,
            5000,
            "trait-changed",
            {
                "person": {"entity": ALICE, "entity_type": "person"},
                "attribute": "test.mood",
                "value": {"category": "calm"},
            },
            subjects=[ALICE],
            participants=[ALICE],
            place=CAFE,
        )
        report = ingest(store, [changed], EventId("10"))
        (row,) = [r for r in _rows(store.dump(), "l0") if r["event_id"] == 10]
    assert row["gist"] == "trait-changed at somewhere, with me"
    assert report.decode_fallbacks == 0 and report.records == 1


def _notice(
    event: int, at: int, publisher: EntityId, body: dict[str, JsonValue], *, until: int
) -> PerceivedEvent:
    """A `notice-published` as the notices pack states it (pr-s31b §5.8), delivered to its audience."""
    notice: dict[str, JsonValue] = {
        "id": event,
        "topic": "news.daily" if "text" in body else "prices.ingredients",
        "publisher": {"entity": publisher, "entity_type": "person"},
        "body": body,
        "issued_at": at,
        "valid_until": until,
    }
    return fact(
        event,
        at,
        "notice-published",
        {"notice": notice},
        subjects=[publisher],
        participants=[publisher],
        place=None,
    )


def test_a_notice_is_remembered_in_the_words_the_notices_pack_gives_it() -> None:
    # FR-1 C5 (ARC-396): notices words its own fact; the cognition plug-in is deleted. The wording here is the one
    # `systems/notices/src/wording.rs` writes for a person's text notice, from another reader's side.
    plain = _notice(10, 10_000, BOB, {"text": "The market opens late tomorrow."}, until=13_600)
    worded = PerceivedEvent.model_validate(
        {
            **plain.model_dump(mode="json"),
            "wording": {
                "text": "{0} posted on news.daily until {1}: «The market opens late tomorrow.»",
                "refs": [{"entity": {"id": str(BOB), "as": "person"}}, {"instant": 13_600}],
            },
        }
    )
    unworded = _notice(11, 10_100, ALICE, {"text": "Fresh bread at noon."}, until=97_200)
    gists, report = _gists([worded, unworded])
    assert gists["10"] == (
        "Bob Achterberg posted on news.daily until Day 1 03:46: «The market opens late tomorrow.»"
    )
    # With no plug-in left, a notice nobody worded is remembered as any unworded fact is.
    assert gists["11"].startswith("notice-published at somewhere")
    assert report.decode_fallbacks == 0


FLOWERS = EntityId("4000000040")


def _economy(
    event: int, kind: str, payload: dict[str, JsonValue], who: list[EntityId]
) -> PerceivedEvent:
    """An economy fact as `systems/economy/src/event.rs` states it: bare seller and buyer ids, typed item."""
    return fact(event, 10_000, kind, payload, subjects=who, participants=who, place=CAFE)


def _item(entity: EntityId) -> JsonValue:
    return {"entity": entity, "entity_type": "item"}


def _sold(event: int, seller: EntityId, buyer: EntityId, price: int) -> PerceivedEvent:
    payload: dict[str, JsonValue] = {
        "seller": seller,
        "buyer": buyer,
        "item": _item(FLOWERS),
        "count": 1,
        "price": price,
        "place": {"entity": CAFE, "entity_type": "place"},
    }
    return _economy(event, "sold", payload, [seller, buyer])


def test_a_sale_is_remembered_by_the_buyer_the_seller_and_a_witness() -> None:
    # AC-g-7: the three gists of §5.9, amounts in minor units, an unnamed item called "an item" (never an id).
    gists, report = _gists(
        [_sold(10, BOB, ALICE, 450), _sold(11, ALICE, BOB, 300), _sold(12, BOB, CAROL, 120)]
    )
    assert gists["10"] == "I bought an item from Bob Achterberg for 450"
    assert gists["11"] == "I sold an item to Bob Achterberg for 300"
    assert gists["12"] == "Carol Mensah bought an item from Bob Achterberg for 120"
    assert not any(FLOWERS in gist for gist in gists.values())
    assert report.decode_fallbacks == 0


def test_a_worded_sale_changes_the_line_and_nothing_else_about_the_record() -> None:
    from mineworld_cognition.memory.render import render

    said: dict[str, JsonValue] = {
        "text": "I bought {0} for {1} at {2}.",
        "refs": [
            {"kind": str(FLOWERS)},
            {"amount": {"value": 267, "unit": "money"}},
            {"entity": {"id": str(CAFE), "as": "place"}},
        ],
    }
    plain = _sold(10, BOB, ALICE, 267)
    worded = PerceivedEvent.model_validate({**plain.model_dump(mode="json"), "wording": said})
    with seat_view() as store:
        names = NameBook(store, {CAFE: "The Daily Bean"})
        names.learn_unit("money", "$", 2)
        names.learn_kind(FLOWERS, "Flowers")
        before, after = render(plain, ALICE, names), render(worded, ALICE, names)
    assert before.gist == "I bought Flowers from someone for 267"
    assert after.gist == "I bought Flowers for $2.67 at The Daily Bean."
    assert replace(after, gist=before.gist) == before


def test_a_sale_seen_once_names_only_who_and_what_i_knew_and_stays_as_it_was() -> None:
    # The shop is seen once. Dan, who buys there, is a stranger then; Bob is known and leaves the town later.
    stranger = EntityId("7999999999")

    def seen(event: int, buyer: EntityId, item: EntityId, price: int) -> PerceivedEvent:
        said: dict[str, JsonValue] = {
            "text": "{0} bought {1} for {2} at {3}.",
            "refs": [
                {"entity": {"id": str(buyer), "as": "person"}},
                {"kind": str(item)},
                {"amount": {"value": price, "unit": "money"}},
                {"entity": {"id": str(CAFE), "as": "place"}},
            ],
        }
        plain = _sold(event, EntityId("48"), buyer, price)
        return PerceivedEvent.model_validate({**plain.model_dump(mode="json"), "wording": said})

    with seat_view() as store:
        names = NameBook.load(store)
        names.learn(CAFE, "The Daily Bean")
        names.learn(BOB, "Bob Achterberg")
        names.learn_unit("money", "$", 2)
        names.learn_kind(FLOWERS, "Flowers")
        unnamed = EntityId("4000000041")
        ingest(
            store,
            [
                seen(10, BOB, FLOWERS, 267),
                seen(11, stranger, FLOWERS, 267),
                seen(12, BOB, unnamed, 9),
            ],
            EventId("12"),
        )
        # Later: another price, the stranger introduced, and no shop, catalogue or unit in sight.
        NameBook.load(store).learn(stranger, "Dan")
        ingest(store, [seen(13, stranger, FLOWERS, 300)], EventId("13"))
        gists = {str(r["event_id"]): str(r["gist"]) for r in _rows(store.dump(), "l0")}
    assert gists == {
        "10": "Bob Achterberg bought Flowers for $2.67 at The Daily Bean.",
        "11": "someone bought Flowers for $2.67 at The Daily Bean.",
        "12": "Bob Achterberg bought an item for $0.09 at The Daily Bean.",
        "13": "Dan bought Flowers for $3.00 at The Daily Bean.",
    }


def test_ask_changes_are_remembered_with_their_prices() -> None:
    item = _item(FLOWERS)
    gists, report = _gists(
        [
            _economy(10, "listed", {"seller": BOB, "item": item, "price": 120}, [BOB]),
            _economy(11, "price-set", {"seller": BOB, "item": item, "from": 120, "to": 150}, [BOB]),
            _economy(12, "withdrawn", {"seller": ALICE, "item": item}, [ALICE]),
        ]
    )
    assert gists["10"] == "Bob Achterberg put an item on sale at 120"
    assert gists["11"] == "Bob Achterberg changed an item from 120 to 150"
    assert gists["12"] == "I took an item off sale"
    assert report.decode_fallbacks == 0


def test_a_sale_names_the_item_when_the_seat_knows_it_and_is_mine_only_when_i_trade() -> None:
    from mineworld_cognition.memory.render import render

    with seat_view() as store:
        names = NameBook(store, {FLOWERS: "Flowers", BOB: "Bob Achterberg"})
        bought = render(_sold(10, BOB, ALICE, 450), ALICE, names)
        seen = render(_sold(11, BOB, CAROL, 450), ALICE, names)
    assert bought.gist == "I bought Flowers from Bob Achterberg for 450"
    assert (bought.mine, bought.importance, bought.salience) == (True, 400, "notable")
    assert (seen.mine, seen.importance) == (False, 300)
    assert any(anchor.entity == FLOWERS for anchor in bought.anchors)


def test_an_ask_changed_in_the_shop_i_keep_is_my_own_act() -> None:
    # The shop's operator is the seller. The fact is about the keeper too, who only so is the one who did it.
    from mineworld_cognition.memory.render import render

    operator, item = EntityId("48"), _item(FLOWERS)
    asks: list[tuple[str, dict[str, JsonValue]]] = [
        ("listed", {"seller": operator, "item": item, "price": 120}),
        ("price-set", {"seller": operator, "item": item, "from": 120, "to": 150}),
        ("withdrawn", {"seller": operator, "item": item}),
    ]
    with seat_view() as store:
        names = NameBook.load(store)
        for kind, payload in asks:
            kept = _economy(10, kind, payload, [operator, ALICE])
            mine, seen = render(kept, ALICE, names), render(kept, CAROL, names)
            assert (mine.mine, mine.importance) == (True, 400), kind
            assert mine.gist.startswith("I "), mine.gist
            assert (seen.mine, seen.importance) == (False, 300), kind
            assert seen.gist.startswith("someone "), seen.gist


def test_an_economy_fact_that_does_not_decode_falls_back_and_is_counted() -> None:
    gists, report = _gists(
        [
            _economy(10, "sold", {"seller": BOB, "item": _item(FLOWERS)}, [BOB]),
            _economy(11, "price-set", {"seller": BOB, "item": _item(FLOWERS), "to": 1}, [BOB]),
        ]
    )
    assert gists["10"].startswith("sold at ")
    assert gists["11"].startswith("price-set at ")
    assert report.decode_fallbacks == 2

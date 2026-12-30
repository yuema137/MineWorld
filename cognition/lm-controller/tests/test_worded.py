"""FR-1 C3: the reader of an owner's wording (`ARC-396`), and the re-ask's refusal relay (§4.6).

Expected strings are written by hand from the references (test rules §25), never captured from the reader.
"""

from __future__ import annotations

from memory_fixtures import ALICE, BOB, CAFE, fact, seat_view
from mineworld_sdk.session import Answered
from mineworld_sdk.wire.contract import PerceivedEvent, Rejected, Wording
from mineworld_sdk.wire.ids import ActionId, EntityId, JsonValue

from mineworld_cognition.controller.consult import refusal_note
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.render import generic, render
from mineworld_cognition.memory.render.worded import duration, read

EMPLOYER = EntityId("48")
NEWSPAPER = EntityId("60")


def _wording(text: str, refs: list[JsonValue], rule: JsonValue = None) -> Wording:
    body: dict[str, JsonValue] = {"text": text, "refs": refs}
    if rule is not None:
        body["rule"] = rule
    return Wording.model_validate(body)


def _deduction() -> Wording:
    return _wording(
        "{0} deducted {1} from my pay for being {2} late for my shift on {3}.",
        [
            {"entity": {"id": str(EMPLOYER), "as": "organization"}},
            {"amount": {"value": 165, "unit": "money"}},
            {"duration": 1921},
            {"instant": 11 * 3600},
        ],
        {"provision": "lateness-fines", "title": "Fines for lateness"},
    )


def test_references_are_substituted_from_the_seats_names_units_and_clock() -> None:
    with seat_view() as store:
        names = NameBook(store, {EMPLOYER: "My employer"})
        names.learn_unit("money", "$", 2)
        got = read(_deduction(), names)
    assert got.text == (
        "My employer deducted $1.65 from my pay for being 33 minutes late for my shift on Day 1 11:00 "
        "(Fines for lateness)."
    )
    assert got.fallbacks == 0


def test_an_unknown_reference_takes_its_generic_label_never_an_id_and_is_counted() -> None:
    # M10: an unknown person is "someone", never the id; an unknown unit is "an amount"; an unknown kind "an item".
    wording = _wording(
        "{0} sold {1} to {2} at {3} for {4}",
        [
            {"entity": {"id": "7999", "as": "person"}},
            {"kind": "4242"},
            {"entity": {"id": "7998", "as": "organization"}},
            {"entity": {"id": "5999", "as": "place"}},
            {"amount": {"value": 200, "unit": "money"}},
        ],
    )
    with seat_view() as store:
        got = read(wording, NameBook(store, {}))
    assert got.text == "someone sold an item to someone at somewhere for an amount"
    assert "7999" not in got.text and "4242" not in got.text
    assert got.fallbacks == 5


def test_a_kind_is_named_from_the_catalogue_given_and_units_survive_a_reload() -> None:
    wording = _wording(
        "buy one {0} for {1} here",
        [{"kind": str(NEWSPAPER)}, {"amount": {"value": 200, "unit": "money"}}],
    )
    with seat_view() as store:
        NameBook(store, {}).learn_unit("money", "$", 2)
        reloaded = NameBook.load(store)
        got = read(wording, reloaded, {NEWSPAPER: "newspaper"})
    assert got.text == "buy one newspaper for $2.00 here"


def test_the_names_of_things_are_kept_apart_from_the_names_of_people() -> None:
    # A purchase is remembered, and read again, where its shop's catalogue is out of sight. What bread is called is
    # not a name this seat could address somebody by.
    wording = _wording("I bought {0}.", [{"kind": str(NEWSPAPER)}])
    with seat_view() as store:
        names = NameBook(store, {})
        names.learn_kind(NEWSPAPER, "The  Daily\nPost")
        names.learn_kind(CAFE, " ")
        reloaded = NameBook.load(store)
        got = read(wording, reloaded)
        assert reloaded.name(NEWSPAPER) is None
        assert dict(reloaded.known()) == {}
        assert reloaded.kind(CAFE) is None
    assert (got.text, got.fallbacks) == ("I bought The Daily Post.", 0)


def test_a_thing_is_called_as_in_sight_then_as_remembered_then_by_a_name_of_its_own() -> None:
    with seat_view() as store:
        names = NameBook(store, {NEWSPAPER: "its own name"})
        assert names.item(NEWSPAPER) == "its own name"
        names.learn_kind(NEWSPAPER, "as remembered")
        assert names.item(NEWSPAPER, {CAFE: "another thing"}) == "as remembered"
        assert names.item(NEWSPAPER, {NEWSPAPER: "as in sight"}) == "as in sight"
        assert names.item(CAFE) is None


def test_durations_count_started_minutes_and_hours() -> None:
    assert [duration(s) for s in (1, 60, 61, 1921, 3600, 3661, 7200)] == [
        "1 minute",
        "1 minute",
        "2 minutes",
        "33 minutes",
        "1 hour",
        "1 hour 2 minutes",
        "2 hours",
    ]


def _worded_fact(wording: Wording | None) -> PerceivedEvent:
    base = fact(
        20,
        41_520,
        "wage-deduction-due",
        {"amount": 165},
        subjects=[ALICE, EMPLOYER],
        participants=[ALICE, EMPLOYER],
        place=None,
    )
    if wording is None:
        return base
    return PerceivedEvent.model_validate(
        {**base.model_dump(mode="json"), "wording": wording.model_dump(mode="json")}
    )


def test_a_worded_fact_never_reaches_the_generic_line_and_keeps_its_record() -> None:
    with seat_view() as store:
        names = NameBook(store, {EMPLOYER: "My employer"})
        names.learn_unit("money", "$", 2)
        worded = render(_worded_fact(_deduction()), ALICE, names)
        plain = render(_worded_fact(None), ALICE, names)
        base = generic(_worded_fact(None), ALICE, names)
    assert worded.gist.startswith("My employer deducted $1.65")
    assert "wage-deduction-due" not in worded.gist
    # An unworded fact renders exactly as before; a worded one changes the line and nothing else.
    assert plain.gist == "wage-deduction-due at somewhere, with me and My employer"
    assert (worded.importance, worded.salience, worded.mine, worded.counterparts) == (
        base.importance,
        base.salience,
        base.mine,
        base.counterparts,
    )
    assert not worded.fallback


def _rejected(rejection: JsonValue, wording: Wording | None = None) -> Answered:
    return Answered(
        action_id=ActionId("9"),
        result=Rejected.model_validate({"rejected": rejection}),
        wording=wording,
    )


def test_the_reask_relays_the_wires_own_refusal_code_never_rejected() -> None:
    # M16: a pack's code for a system rejection, the kernel kind's snake-case name otherwise.
    system = _rejected({"system": {"code": "insufficient-funds", "detail": "a developer note"}})
    assert refusal_note(system, None) == "insufficient-funds"
    assert refusal_note(_rejected("too_far_away"), None) == "too_far_away"
    unavailable = Answered(action_id=ActionId("9"), result="unavailable")
    assert refusal_note(unavailable, None) == "unavailable"


def test_a_worded_refusal_is_read_in_place_of_its_code() -> None:
    wording = _wording(
        "I cannot fine {0} again today", [{"entity": {"id": str(BOB), "as": "person"}}]
    )
    answer = _rejected({"system": {"code": "already-fined", "detail": None}}, wording)
    with seat_view() as store:
        names = NameBook(store, {BOB: "Bob Achterberg"})
        note = refusal_note(answer, lambda w: read(w, names).text)
    assert note == "I cannot fine Bob Achterberg again today"
    assert refusal_note(answer, None) == "already-fined"


def test_places_are_somewhere_when_unknown() -> None:
    wording = _wording("I arrived at {0}", [{"entity": {"id": str(CAFE), "as": "place"}}])
    with seat_view() as store:
        assert read(wording, NameBook(store, {})).text == "I arrived at somewhere"
        assert read(wording, NameBook(store, {CAFE: "the café"})).text == "I arrived at the café"


def test_one_fact_in_two_observers_words_is_one_fact_to_a_shared_home() -> None:
    # FR-1 Gate discovery D-12 (I-FR-2): the wording is presentation, never identity. Two seats of one home perceived
    # the same deduction worded for each; the home's digest of the fact is the same, and the unworded one's too.
    from mineworld_cognition.memory.ingest import digest

    mine = _worded_fact(_deduction())
    theirs = _worded_fact(
        _wording(
            "{0}'s pay was docked {1}.",
            [{"entity": {"id": str(ALICE), "as": "person"}}, {"duration": 1}],
        )
    )
    assert digest(mine) == digest(theirs) == digest(_worded_fact(None))

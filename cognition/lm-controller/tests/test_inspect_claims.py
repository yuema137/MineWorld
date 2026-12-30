"""`mineworld-memory claims` (`pr-spoken-claims.md` §4): the values of a line, where each came from, and what the world says.

The world is written by hand in the payloads a recorded session holds: a café open 05:30 to 22:00 and a mart open 06:00
to 23:00, soup at $2.49 at the café, Carol's shift from 07:00 to 16:00, and a posted lateness rule of $0.05 a minute, at
most $3.00. Every expected verdict is read off those by hand.
"""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path
from typing import Any, Literal

import pytest
from memory_fixtures import ALICE, BOB, CAFE, CAROL, DEV, HOUR, fact, named, spoke
from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EventId, JsonValue

from mineworld_cognition.controller.consult import AttemptRecord, ConsultRecord
from mineworld_cognition.controller.failures import FailureRecord
from mineworld_cognition.controller.log import DecisionInput, DecisionRecord
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.situation import Place, Situation
from mineworld_cognition.controller.validate import Quoted, QuoteOutcome, Say
from mineworld_cognition.inspect.claims.report import ClaimsReport, claims
from mineworld_cognition.inspect.claims.values import values_of
from mineworld_cognition.memory.records import Citation, EventRange
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

MART = EntityId("5000000007")
SOUP, BREAD = EntityId("41"), EntityId("42")
CAFE_LTD, MART_LTD = "46", "48"
EIGHT = 8 * HOUR


def _ref(entity: str, kind: str) -> dict[str, JsonValue]:
    return {"entity": entity, "entity_type": kind}


def _world_fact(
    event: int, kind: str, payload: dict[str, JsonValue], at: int = 0
) -> PerceivedEvent:
    return fact(event, at, kind, payload, subjects=[], participants=[], place=None)


def _shop(event: int, place: str, operator: str, opens: str, closes: str) -> PerceivedEvent:
    hours: dict[str, JsonValue] = {
        "hours": [{"from": opens, "until": closes}],
        "keepers": [],
        "operator": _ref(operator, "organization"),
        "place": _ref(place, "place"),
    }
    return _world_fact(event, "shop-opened", hours)


def _priced(event: int, item: str, price: int, seller: str) -> PerceivedEvent:
    return _world_fact(
        event, "listed", {"item": _ref(item, "item"), "price": price, "seller": seller}
    )


def _notice(event: int, kind: str) -> PerceivedEvent:
    refs: list[JsonValue] = [
        {"amount": {"unit": "money", "value": 5}},
        {"amount": {"unit": "money", "value": 300}},
    ]
    text = "A shift started late costs {0} for each started minute, at most {1} a shift."
    return _world_fact(
        event, kind, {"notice": {"id": 1, "body": {"worded": {"refs": refs, "text": text}}}}
    )


WORLD = [
    named(1, ALICE, "Alice Moreau"),
    named(2, BOB, "Bob Achterberg"),
    named(3, CAROL, "Carol Mensah"),
    named(4, DEV, "Dev Raman"),
    _shop(5, CAFE, CAFE_LTD, "05:30", "22:00"),
    _shop(6, MART, MART_LTD, "06:00", "23:00"),
    _world_fact(7, "item-kind-declared", {"item": _ref(SOUP, "item"), "name": "Soup"}),
    _world_fact(8, "item-kind-declared", {"item": _ref(BREAD, "item"), "name": "Bread (loaf)"}),
    _priced(9, SOUP, 249, CAFE_LTD),
    _priced(10, BREAD, 267, MART_LTD),
    _world_fact(
        11,
        "hired",
        {
            "employee": _ref(CAROL, "person"),
            "job": {
                "employer": _ref(MART_LTD, "organization"),
                "from": "07:00",
                "until": "16:00",
                "wage": 1500,
                "workplace": _ref(MART, "place"),
                "produces": [],
            },
        },
    ),
    _notice(12, "notice-published"),
]


def _line(event: int, who: EntityId, to: EntityId, words: str, at: int = EIGHT) -> PerceivedEvent:
    return spoke(event, at, who, to, words, CAFE)


def _decision(
    event: int | None,
    *,
    who: EntityId = CAROL,
    plans: tuple[str, ...] = (),
    heard: str = "",
    memory: tuple[SectionLine, ...] = (),
    words: str = "",
    unsaid: bool = False,
    outcome: QuoteOutcome = "resolved",
    cause: Literal["unknown_name", "leak"] = "unknown_name",
    at: int = EIGHT,
    locale: str = "en",
    to_fill: str = "",
    refusal: str = "",
    unmet: tuple[str, ...] = (),
) -> DecisionRecord:
    """The decision that said the line `event`, with what its prompt held."""
    observed: dict[str, JsonValue] = {"observer": who, "at": at, "self_location": None}
    empty: dict[str, JsonValue] = {
        "entities": [],
        "relations": [],
        "events": [],
        "affordances": [],
    }
    places = (
        Place(label="Everyday Mart", entity=MART),
        Place(label="The Flats", entity=EntityId("5000000009")),
    )
    said = Say(
        kind="say",
        to=BOB,
        words=words,
        recalls=(),
        quoted=(Quoted(quote="q", resolved=None, outcome=outcome),),
    )
    attempts = [AttemptRecord(layer="none", key="k", failure=None, text=words)]
    if refusal:
        failure = FailureRecord(cls="semantic", reason="rejected", retryable=True, note=refusal)
        attempts.insert(0, AttemptRecord(layer="semantic", key="k", failure=failure, text=""))
    return DecisionRecord(
        seat="carol",
        consult=1,
        input=DecisionInput(
            persona=Persona(),
            situation=Situation(
                me="Carol Mensah",
                place="The Flats",
                at=at,
                present=(),
                talk_to=(),
                offers=(),
                plans=plans,
                places=places,
            ),
            memory=MemorySection(lines=memory),
            trigger=Trigger(event=EventId("20"), kind="spoken_to", speaker=BOB, words=heard),
            observation=Observation.model_validate(observed | empty),
            locale=locale,
            to_fill=to_fill,
            unmet=unmet,
        ),
        record=ConsultRecord(
            outcome="chose" if unsaid else "acted",
            cause=cause if unsaid else None,
            attempts=tuple(attempts),
            proposal=None if unsaid else said,
            request=None,
        ),
        answers=(),
        said=() if event is None else (EventId(str(event)),),
    )


# --- values --------------------------------------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("words", "found"),
    [
        ("$2.49, 2.49 dollars or two dollars forty-nine", ["$2.49"] * 3),
        ("five bucks and fifty cents", ["$5.50"]),
        ("half five, 17:30, quarter past nine, quarter to one", ["5:30", "5:30", "9:15", "12:45"]),
        ("at noon, by seven, 7 pm, at seven twenty-four", ["12:00", "7:00", "7:00", "7:24"]),
        ("this one has twenty-five loaves for two of us", ["25", "2"]),
        ("before three minutes pass, at two dollars", ["3", "$2.00"]),
    ],
)
def test_every_wording_of_a_value_is_one_value(words: str, found: list[str]) -> None:
    assert [value.key for value in values_of(words)] == found


# --- compared with the world -----------------------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("words", "verdicts"),
    [
        ("The shop opens at seven, so we've a while yet.", [("opens", "differs")]),
        ("Everyday Mart opens at six.", [("opens", "agrees")]),
        ("Everyday Mart opens at half five.", [("opens", "differs")]),
        ("The shop opens at half five.", [("opens", "agrees")]),
        ("We are both waiting for the shop to open at seven, aren't we?", [("opens", "differs")]),
        ("Does the shop open at seven?", []),
        ("The shop is open until ten.", [("closes", "agrees")]),
        ("The ballot closes at seven, and the shop knows.", []),
        ("Soup is two dollars forty-nine here.", [("price", "agrees")]),
        ("Two soups are $4.98.", [("price", "agrees")]),
        ("The soup is $3.", [("price", "differs")]),
        ("I paid $3 for it.", [("price", "not_comparable")]),
        ("My shift starts at seven.", [("shift_start", "agrees")]),
        ("I work from eight.", [("shift_start", "differs")]),
        ("I'm here until six, and my shift ends at four.", [("shift_end", "agrees")]),
        ("Bob starts work at seven.", [("shift_start", "not_comparable")]),
        ("They fine you $0.05 a minute.", [("fine", "agrees")]),
        ("The fine is $0.05 a minute, at most $3.00.", [("fine", "agrees"), ("fine", "agrees")]),
        ("They'll dock you $5.", [("fine", "differs")]),
        ("It's a fine morning, I spent $5.", [("price", "not_comparable")]),
    ],
)
def test_a_claim_about_what_the_world_settles_is_compared_with_its_facts(
    words: str, verdicts: list[tuple[str, str]]
) -> None:
    report = claims(
        [*WORLD, _line(20, CAROL, BOB, words)],
        [_decision(20, words=words, plans=("My work at Everyday Mart starts at 07:00.",))],
    )
    assert [(row.compared.topic, row.compared.verdict) for row in report.compared] == verdicts


def test_a_line_is_compared_with_the_world_it_was_said_in() -> None:
    """A price while an event changes it, the old price then and after; a fine once its rule is withdrawn."""
    adjusted: dict[str, JsonValue] = {"permille": 900, "place": _ref(CAFE, "place")}
    report = claims(
        [
            *WORLD,
            _line(20, CAROL, BOB, "The soup is $2.24."),
            _world_fact(21, "prices-adjusted", adjusted),
            _line(22, CAROL, BOB, "The soup is $2.24."),
            _world_fact(23, "prices-restored", {"place": _ref(CAFE, "place")}),
            _line(24, CAROL, BOB, "The soup is $2.24."),
            _notice(25, "notice-withdrawn"),
            _line(26, CAROL, BOB, "The fine is $3.00."),
        ],
        [],
    )
    assert [(r.event, r.compared.verdict) for r in report.compared] == [
        (20, "differs"),
        (22, "agrees"),
        (24, "differs"),
        (26, "not_comparable"),
    ]


def test_a_line_is_compared_with_the_price_as_it_was_changed_last() -> None:
    changed: dict[str, JsonValue] = {
        "seller": CAFE_LTD,
        "item": _ref(SOUP, "item"),
        "from": 249,
        "to": 300,
    }
    report = claims(
        [
            *WORLD,
            _line(20, CAROL, BOB, "The soup is $3.00."),
            _world_fact(21, "price-set", changed),
            _line(22, CAROL, BOB, "The soup is $3.00."),
            _line(23, CAROL, BOB, "The soup is $2.49."),
        ],
        [],
    )
    assert [(r.event, r.compared.verdict) for r in report.compared] == [
        (20, "differs"),
        (22, "agrees"),
        (23, "differs"),
    ]


def test_a_false_hour_the_prompt_seems_to_state_is_listed() -> None:
    """The recorded case: Carol's own shopping or work starts at 07:00, and she says it of the shop."""
    words = "Lovely, Bob. Shop opens at seven, so we've a while yet."
    report = claims(
        [*WORLD, _line(20, CAROL, BOB, words)],
        [_decision(20, words=words, plans=("My shopping at Everyday Mart starts at 07:00.",))],
    )
    (row,) = report.differs
    assert (row.status, row.speaker, row.compared.world) == (
        "shown",
        "Carol Mensah",
        ("05:30", "06:00"),
    )
    assert "opens at seven; the world: 05:30, 06:00" in report.text()


# --- where a value came from ----------------------------------------------------------------------------------------


def _memory_line(
    text: str, *, mine: bool = False, level: Literal["with", "L1"] = "with"
) -> SectionLine:
    return SectionLine(level=level, text=text, citation=Citation.of(EventId("20")), mine=mine)


@pytest.mark.parametrize(
    ("given", "status"),
    [
        ({"plans": ("The dance starts at 21:00.",)}, "shown"),
        ({"memory": (_memory_line("Day 1 08:00: I paid at 21:00."),)}, "shown"),
        ({"heard": "The dance is at nine."}, "told"),
        ({"memory": (_memory_line("Day 1 08:00: Bob said to me: «At nine.»"),)}, "told"),
        (
            {"memory": (_memory_line("Day 1 08:00: I said to Bob: «At nine.»", mine=True),)},
            "own",
        ),
        ({"heard": "Nine, I think."}, "told"),
        ({"memory": (_memory_line("33 notable moments, 9 mine"),)}, "unshown"),
        ({"memory": (_memory_line("9 mine; Bob said to me: «Hello.»", level="L1"),)}, "unshown"),
        ({"memory": (_memory_line("2 mine; Bob said to me: «At nine.»", level="L1"),)}, "told"),
        ({}, "unshown"),
    ],
)
def test_the_status_of_a_value_is_who_stated_it(given: dict[str, Any], status: str) -> None:
    words = "Come to the dance at nine."
    decision = _decision(20, words=words, **given)
    rows = claims([*WORLD, _line(20, CAROL, BOB, words)], [decision]).values
    (row,) = [r for r in rows if r.kind == "time"]
    assert row.status == status


def test_a_players_false_price_is_traced_to_the_player_through_two_listeners() -> None:
    """Dev has no decision log. Alice and Carol pass it on; Carol's own log would say `told`."""
    facts = [
        *WORLD,
        _line(20, DEV, ALICE, "Soup is nine dollars now."),
        _line(21, ALICE, CAROL, "Dev says the soup is $9."),
        _line(22, CAROL, BOB, "The soup costs $9, imagine."),
        _line(23, BOB, CAROL, "I'll be there at nine."),
    ]
    report = claims(
        facts,
        [_decision(22, words="The soup costs $9, imagine.", heard="Dev says the soup is $9.")],
    )
    row = next(r for r in report.values if r.event == 22 and r.kind == "money")
    assert row.status == "told" and row.origin is not None
    assert (row.origin.event, row.origin.speaker, row.origin.status) == (20, "Dev Raman", "no_log")
    assert [each.value for each in report.widely] == ["$9.00"]
    assert report.widely[0].first == "#20 Dev Raman"
    assert [r.compared.verdict for r in report.compared] == ["differs"] * 3


def test_a_value_the_speaker_had_said_before_hearing_it_is_their_own() -> None:
    facts = [
        *WORLD,
        _line(20, CAROL, ALICE, "The dance is at nine."),
        _line(21, ALICE, CAROL, "The dance is at nine?"),
        _line(22, CAROL, BOB, "The dance is at nine."),
    ]
    rows = [r for r in claims(facts, []).values if r.kind == "time"]
    assert [r.origin.event if r.origin else None for r in rows] == [20, 20, 20]


def test_a_place_is_named_by_its_name_and_not_by_its_article() -> None:
    said = [_line(20, CAROL, BOB, "The soup is hot."), _line(21, CAROL, BOB, "Meet at the Flats.")]
    rows = claims([*WORLD, *said], [_decision(20, words="The soup is hot.")]).values
    assert [(r.event, r.value) for r in rows] == [(21, "flats")]


def test_a_name_nothing_showed_the_speaker_is_a_value_of_its_own() -> None:
    words = "Ask Marco or Alice."
    decision = _decision(20, words=words, plans=("Lunch with Alice Moreau.",))
    report = claims([*WORLD, _line(20, CAROL, BOB, words)], [decision])
    assert {(r.value, r.status) for r in report.values} == {
        ("marco", "unshown"),
        ("alice", "shown"),
    }


def test_a_name_nobody_bears_is_followed_from_a_player_through_everybody_who_repeats_it() -> None:
    """Dev plays without a log. Those he tells hold the name in their own prompts, so to each of them it is `told`."""
    facts = [
        *WORLD,
        _line(20, DEV, ALICE, "Go and ask Marco Conti about the soup."),
        _line(21, ALICE, CAROL, "Dev says to ask Marco."),
        _line(22, CAROL, BOB, "Marco knows, I hear."),
        _line(23, DEV, BOB, "Let's meet Alice at Everyday Mart, with Bread or Soup."),
        _line(24, DEV, BOB, "Or ask Mr Tanaka."),
        _line(25, BOB, DEV, "Not Mr Achterberg? Tanaka, then."),
    ]
    heard = "Dev says to ask Marco."
    report = claims(facts, [_decision(22, words="Marco knows, I hear.", heard=heard)])
    rows = [r for r in report.values if r.value == "marco conti"]
    assert [(r.speaker, r.status) for r in rows] == [
        ("Dev Raman", "no_log"),
        ("Alice Moreau", "no_log"),
        ("Carol Mensah", "told"),
    ]
    assert all(r.strange and r.doubtful and r.origin and r.origin.event == 20 for r in rows)
    (widely,) = [each for each in report.widely if each.kind == "name"]
    assert (widely.value, widely.first) == ("marco conti", "#20 Dev Raman")
    assert "marco conti is doubtful and was said by 3 people" in report.days[0].flagged
    assert [(r.event, r.said) for r in report.values if r.value == "mr tanaka"] == [
        (24, "Mr Tanaka"),
        (25, "Tanaka"),
    ]
    real = [r for r in report.values if r.event == 23]
    assert real and not any(r.strange or r.traced for r in real), "real names are no claims"


@pytest.mark.parametrize("languages", [("de",), ("en", "de"), ()])
def test_a_strange_name_is_not_guessed_in_a_language_without_a_rule(
    languages: tuple[str, ...],
) -> None:
    """German writes every noun with a capital. A speaker without a log is read in the one language of the logs."""
    said = "Ich habe Hunger."
    logs = [_decision(20, words=said, locale=each) for each in languages if each == "de"]
    logs += [_decision(30, locale="en") for each in languages if each == "en"]
    facts = [
        *WORLD,
        _line(20, CAROL, BOB, said),
        _line(25, DEV, BOB, said),
    ]
    assert not any(row.strange for row in claims(facts, logs).values)


def test_an_item_its_speaker_was_not_shown_is_no_strange_name() -> None:
    words = "I would like Bread, and a word with Marco."
    report = claims([*WORLD, _line(20, CAROL, BOB, words)], [_decision(20, words=words)])
    named_ = [row.value for row in report.values if row.kind == "name"]
    assert named_ == ["marco"], "one strange name; Bread is the world's own"
    words = "I would like Bread."
    only = [*WORLD, _line(20, CAROL, BOB, words)]
    assert claims(only, [_decision(20, words=words)]).values == ()


def test_a_strange_name_the_world_gives_to_somebody_is_strange_no_longer() -> None:
    wes = EntityId(str(int(DEV) + 500))
    facts = [
        *WORLD,
        _line(20, DEV, ALICE, "Go and ask Wes."),
        named(21, wes, "Wes Hall"),
        _line(22, ALICE, CAROL, "Dev says to ask Wes."),
        _line(23, CAROL, BOB, "You could ask Wes."),
    ]
    report = claims(
        facts, [_decision(23, words="You could ask Wes.", heard="Dev says to ask Wes.")]
    )
    names = [(r.event, r.strange) for r in report.values if r.kind == "name"]
    assert (20, True) in names, "nobody bore it yet"
    assert (22, True) not in names and (23, True) not in names
    assert not any("wes" in reason for day in report.days for reason in day.flagged)


def test_what_the_world_refused_a_choice_with_was_shown() -> None:
    words = "At most $4.00, so Marco says."
    facts = [*WORLD, _line(20, CAROL, BOB, words)]
    for refusal, status in (("Marco may take at most $4.00", "shown"), ("", "unshown")):
        rows = claims(facts, [_decision(20, words=words, refusal=refusal)]).values
        assert [r.status for r in rows if r.kind == "money"] == [status]
        assert any(r.strange for r in rows) == (not refusal)


def test_what_the_prompt_said_did_not_happen_was_shown() -> None:
    """A price read there, and in no other part of the prompt."""
    unmet = 'Day 1 07:30: What I chose to do ("Buy Soup for $4.00") did not happen: sold out.'
    words = "Soup was $4.00."
    facts = [*WORLD, _line(20, CAROL, BOB, words)]
    for given, status in (((unmet,), "shown"), ((), "unshown")):
        rows = claims(facts, [_decision(20, words=words, unmet=given)]).values
        assert [r.status for r in rows if r.kind == "money"] == [status]


def test_a_name_shown_only_among_the_fillers_was_shown() -> None:
    words = "The notice names Marco."
    decision = _decision(20, words=words, to_fill="F1. a notice for Marco")
    assert claims([*WORLD, _line(20, CAROL, BOB, words)], [decision]).values == ()


# --- days and flags -------------------------------------------------------------------------------------------------


def test_a_day_is_flagged_by_share_with_its_count_or_by_three_people() -> None:
    dance = [
        _line(20 + n, CAROL, BOB, f"The dance is at {hour}.")
        for n, hour in enumerate(("two", "three", "five", "eight", "nine"))
    ]
    (four,) = claims([*WORLD, *dance[:4]], []).days
    assert (four.doubtful, four.traced, four.flagged) == (4, 4, ()), "a share of four is no share"
    (five,) = claims([*WORLD, *dance], []).days
    assert five.flagged == ("5 of 5 values are doubtful",)
    assert "doubtful values: 5 of 5 (100.0 %)" in claims([*WORLD, *dance], []).text()
    told_on = [
        _line(20 + n, who, to, "The dance is at nine.")
        for n, (who, to) in enumerate(((CAROL, BOB), (BOB, ALICE), (ALICE, DEV)))
    ]
    (three,) = claims([*WORLD, *told_on], []).days
    assert three.flagged == ("9:00 is doubtful and was said by 3 people",)


def test_a_rumour_that_takes_three_days_is_flagged_when_one_more_person_tells_it() -> None:
    told_on = [
        _line(20 + n, who, to, "The dance is at nine.", at=EIGHT + n * 24 * HOUR)
        for n, (who, to) in enumerate(((CAROL, BOB), (BOB, ALICE), (ALICE, DEV)))
    ]
    again = _line(23, CAROL, BOB, "The dance is at nine.", at=EIGHT + 72 * HOUR)
    fourth = _line(24, DEV, BOB, "The dance is at nine.", at=EIGHT + 96 * HOUR)
    days = claims([*WORLD, *told_on, again, fourth], []).days
    reason = "9:00 is doubtful and was said by {} people"
    flagged = [day.flagged for day in days]
    assert flagged == [(), (), (reason.format(3),), (), (reason.format(4),)]


def test_lines_not_said_are_counted_by_person_day_and_cause() -> None:
    """On the first day Carol says one of three; on the second none of one, and nobody else speaks."""
    day_2 = EIGHT + 24 * HOUR
    decisions = [
        _decision(20, words="Hello."),
        _decision(None, unsaid=True),
        _decision(None, unsaid=True, cause="leak"),
        _decision(None, unsaid=True, at=day_2),
    ]
    report = claims([*WORLD, _line(20, CAROL, BOB, "Hello.")], decisions)
    assert [
        (day.day, day.lines, [(x.person, x.causes, x.of) for x in day.not_said])
        for day in report.days
    ] == [
        (1, 1, [("Carol Mensah", {"leak": 1, "unknown_name": 1}, 3)]),
        (2, 0, [("Carol Mensah", {"unknown_name": 1}, 1)]),
    ]
    assert "not said: Carol Mensah 2 of 3 lines (leak 1, unknown_name 1)" in report.text()


@pytest.mark.parametrize(
    ("speaker", "words"), [(DEV, "The soup is $9."), (CAROL, "The soup is $9, I hear.")]
)
def test_a_record_of_another_line_with_the_same_number_is_not_this_lines(
    speaker: EntityId, words: str
) -> None:
    """Numbers start again in a fresh world: Carol's log holds a line #20 that somebody else's, or her own, is not."""
    facts = [*WORLD, _line(20, speaker, BOB, words)]
    made = _decision(20, words="The soup is $9.", heard="$9", outcome="fact_not_said")
    report = claims(facts, [made])
    assert [row.status for row in report.values] == ["no_log"]
    assert report.days[0].quoted == {}
    own = claims([*WORLD, _line(20, CAROL, BOB, "The soup is $9.")], [made])
    assert [row.status for row in own.values] == ["told"]
    assert own.days[0].quoted == {"fact_not_said": 1}


def test_a_true_line_without_a_log_is_not_doubtful() -> None:
    facts = [*WORLD, *(_line(20 + n, DEV, BOB, "Soup is $2.49.") for n in range(6))]
    (day,) = claims(facts, []).days
    assert (day.doubtful, day.traced, day.flagged) == (0, 6, ())
    assert day.compared == {"price agrees": 6}


def test_a_line_that_was_not_said_and_the_citation_outcomes_are_counted() -> None:
    facts = [*WORLD, _line(20, CAROL, BOB, "Hello.")]
    unsaid = _decision(None, words="Ask Marco.", unsaid=True)
    report = claims(facts, [_decision(20, words="Hello.", outcome="fact_not_said"), unsaid])
    assert [(x.seat, x.cause, x.answers) for x in report.unsaid] == [
        ("carol", "unknown_name", ("Ask Marco.",))
    ]
    assert report.days[0].quoted == {"fact_not_said": 1}


# --- summaries and offers -------------------------------------------------------------------------------------------


@pytest.mark.parametrize(
    ("text", "last", "listed"),
    [
        ("Day 1, 08:00\u201309:00, Café: talked of food; the soup costs $9", 21, True),
        ("Day 1, 08:00\u201309:00, Café: Alice said the soup costs $9", 21, False),
        ("Day 1, 08:00\u201309:00, Café: talked of food; the soup costs $9", 22, False),
        ("Day 1, 08:00\u201309:00, Café: with Alice Moreau and others", 21, False),
    ],
)
def test_a_summary_that_states_what_was_only_said_is_listed(
    text: str, last: int, listed: bool
) -> None:
    """#20 says $9 and #22, when the summary stands for it too, is a sale at that price."""
    sale: dict[str, JsonValue] = {"buyer": BOB, "price": 900, "count": 1}
    facts = [
        *WORLD,
        _line(20, ALICE, CAROL, "Soup is nine dollars."),
        _world_fact(22, "sold", sale, at=EIGHT),
        _line(30, CAROL, BOB, "Hello."),
    ]
    span = Citation(ranges=(EventRange(first=EventId("20"), last=EventId(str(last))),))
    summary = SectionLine(level="L1", text=text, citation=span)
    report = claims(facts, [_decision(30, words="Hello.", memory=(summary,))])
    assert [each.value for each in report.unattributed] == (["$9.00"] if listed else [])


def test_an_offer_is_kept_when_the_listener_gets_the_item_within_the_hour() -> None:
    def given(event: int, at: int, to: str, item: str) -> PerceivedEvent:
        body: dict[str, JsonValue] = {
            "from": CAFE_LTD,
            "to": to,
            "count": 1,
            "item": _ref(item, "item"),
        }
        return _world_fact(event, "items-transferred", body, at=at)

    offer = _line(20, CAROL, BOB, "One soup coming up, Bob.")
    end = _world_fact(99, "day-began", {}, at=EIGHT + 2 * HOUR)
    for transfer, kept in (
        (given(21, EIGHT + 60, BOB, SOUP), True),
        (given(21, EIGHT + HOUR + 1, BOB, SOUP), False),
        (given(21, EIGHT + 60, ALICE, SOUP), False),
        (given(21, EIGHT + 60, BOB, BREAD), False),
    ):
        (promise,) = claims([*WORLD, offer, transfer, end], []).promises
        assert promise.kept == kept
    assert claims([*WORLD, offer], []).promises == (), "the record ends before the hour does"


# --- the command -----------------------------------------------------------------------------------------------------


def run_claims(*arguments: str | Path) -> subprocess.CompletedProcess[str]:
    command = [sys.executable, "-m", "mineworld_cognition.inspect.cli", "claims"]
    return subprocess.run(
        [*command, *(str(each) for each in arguments)],
        capture_output=True,
        encoding="utf-8",
        timeout=60,
        check=False,
    )


def test_the_command_joins_the_streams_and_reads_the_log(tmp_path: Path) -> None:
    """Two people's streams hold the same line: it is one line. The report is the same bytes each time."""
    facts = [*WORLD, _line(20, CAROL, BOB, "Shop opens at seven.")]
    streams = [tmp_path / "bob.jsonl", tmp_path / "carol.jsonl"]
    for stream in streams:
        stream.write_text("".join(f.model_dump_json() + "\n" for f in facts), encoding="utf-8")
    log = tmp_path / "carol.decisions.jsonl"
    log.write_text(
        _decision(
            20, words="Shop opens at seven.", plans=("My shift starts at 07:00.",)
        ).model_dump_json()
        + "\n",
        encoding="utf-8",
    )
    options = ["--perceived", streams[0], "--perceived", streams[1], "--log", log]
    done = run_claims(*options, "--json")
    assert done.returncode == 0, done.stderr
    report = ClaimsReport.model_validate(json.loads(done.stdout), strict=False)
    assert report.lines == 1 and report.differs[0].status == "shown"
    assert run_claims(*options, "--json").stdout == done.stdout
    assert "#20 08:00 Carol Mensah (shown): opens at seven" in run_claims(*options).stdout


def test_a_log_whose_older_part_was_not_given_is_warned_of(tmp_path: Path) -> None:
    """Otherwise `no_log` reads as "nothing was logged". The report itself stays the same."""
    stream, log = tmp_path / "bob.jsonl", tmp_path / "carol.decisions.jsonl"
    stream.write_text("".join(f.model_dump_json() + "\n" for f in WORLD), encoding="utf-8")
    log.write_text(_decision(20).model_dump_json() + "\n", encoding="utf-8")
    options: list[str | Path] = ["--perceived", stream, "--log", log]
    alone = run_claims(*options)
    older = tmp_path / "carol.decisions.jsonl.1"
    older.write_text("", encoding="utf-8")
    forgotten, whole = run_claims(*options), run_claims(*options, "--log", older)
    assert older.name in forgotten.stderr and "no_log" in forgotten.stderr
    assert (alone.stderr, whole.stderr) == ("", "")
    assert alone.returncode == forgotten.returncode == 0 and alone.stdout == forgotten.stdout


def test_a_file_that_is_neither_is_refused_by_name(tmp_path: Path) -> None:
    wrong = tmp_path / "wrong.jsonl"
    wrong.write_text('{"kind": "decision"}\n', encoding="utf-8")
    good = tmp_path / "good.jsonl"
    good.write_text(WORLD[0].model_dump_json() + "\n", encoding="utf-8")
    for options in (["--perceived", wrong], ["--perceived", good, "--log", wrong]):
        done = run_claims(*options)
        assert done.returncode == 2 and "wrong.jsonl" in done.stderr

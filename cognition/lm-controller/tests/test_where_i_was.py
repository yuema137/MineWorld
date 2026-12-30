"""Where I was comes from my own movement, never from the place of a fact I took part in (#1090)."""

from __future__ import annotations

from memory_fixtures import (
    ALICE,
    BOB,
    CAFE,
    CAROL,
    PARK,
    arrived,
    conversation_ended,
    entered,
    fact,
    names_of_everyone,
    rows,
    seat_view,
    spoke,
)
from mineworld_sdk.wire.contract import PerceivedEvent

from mineworld_cognition.memory.ingest import ingest

T = 2 * 3600


def _episodes(facts: list[PerceivedEvent], frame: int) -> list[tuple[object, object, set[object]]]:
    """(place, last fact, with whom) of each episode of play, the facts read `frame` at a time."""
    facts = [*names_of_everyone(), *facts]
    with seat_view() as store:
        for start in range(0, len(facts), frame):
            batch = facts[start : start + frame]
            ingest(store, batch, batch[-1].id)
        dump = store.dump()
    who: dict[object, set[object]] = {}
    for row in rows(dump, "episode_who"):
        who.setdefault(row["episode"], set()).add(str(row["entity"]))
    return [
        (str(row["place"]), int(str(row["last_key"])), who.get(row["episode"], set()))
        for row in rows(dump, "episodes")
        if int(str(row["last_key"])) >= 10
    ]


def _dusk(event: int, at: int) -> PerceivedEvent:
    return fact(event, at, "light-changed", None, subjects=[], participants=[], place=None)


def test_a_talk_that_ends_after_i_left_leaves_me_where_i_am() -> None:
    # I talk with Bob in the café and walk to the park. Five minutes later the talk is over, and that is stated in the
    # café. Hours later the light changes, then Carol comes and speaks to me: I was in the park all the time.
    facts = [
        arrived(10, T, ALICE, CAFE),
        spoke(11, T + 10, ALICE, BOB, "I am off to the park.", CAFE),
        entered(12, T + 60, ALICE, CAFE, PARK),
        conversation_ended(13, T + 310, ALICE, BOB, CAFE, T + 10, T + 10, 1, how="silence"),
        _dusk(14, T + 9000),
        spoke(15, T + 9600, CAROL, ALICE, "There you are.", PARK),
    ]
    expected = [
        (str(CAFE), 11, {str(BOB)}),
        (str(PARK), 13, set[object]()),
        (str(PARK), 15, {str(CAROL)}),
    ]
    for frame in (len(facts) + 4, 1):
        assert _episodes(facts, frame) == expected, f"read {frame} at a time"


def test_a_day_begins_where_i_first_find_myself() -> None:
    # The world begins: Bob is stated in the café and Carol in the park before I am stated in the park. Neither says
    # where I am. Nothing of it is worth telling yet, so the episode takes its place from what does: Carol is there.
    facts = [
        arrived(10, T - 60, BOB, CAFE),
        arrived(11, T - 30, CAROL, PARK),
        arrived(12, T, ALICE, PARK),
    ]
    for frame in (len(facts), 1):
        with seat_view() as store:
            for start in range(0, len(facts), frame):
                batch = facts[start : start + frame]
                ingest(store, batch, batch[-1].id)
            dump = store.dump()
        found = [(str(e["place"]), e["opened_at"], e["records"]) for e in rows(dump, "episodes")]
        assert found == [(str(PARK), T, 3)], f"read {frame} at a time"
        assert [str(row["entity"]) for row in rows(dump, "episode_who")] == [str(CAROL)]


def test_an_episode_says_who_was_with_me_and_not_whom_i_had_left() -> None:
    # As above, and Carol speaks to me before the café tells that my talk with Bob is over.
    facts = [
        *names_of_everyone(),
        arrived(9, T - 60, BOB, CAFE),
        arrived(10, T, ALICE, CAFE),
        spoke(11, T + 10, ALICE, BOB, "I am off to the park.", CAFE),
        entered(12, T + 60, ALICE, CAFE, PARK),
        spoke(13, T + 90, CAROL, ALICE, "There you are.", PARK),
        conversation_ended(14, T + 310, BOB, ALICE, CAFE, T + 10, T + 10, 1, how="silence"),
        spoke(15, T + 9600, CAROL, ALICE, "Still here?", PARK),
    ]
    with seat_view() as store:
        ingest(store, facts, facts[-1].id)
        texts = [str(row["text"]) for row in rows(store.dump(), "episodes")]
    assert texts[1].startswith("Day 1, 02:00\N{EN DASH}02:00, somewhere: with Bob Achterberg; ")
    assert texts[2] == (
        "Day 1, 02:01\N{EN DASH}02:05, somewhere: with Carol Mensah; 3 notable moments, 1 mine; "
        "Carol Mensah said to me: «There you are.»"
    )


def test_until_i_know_where_i_am_the_first_fact_with_a_place_says_it() -> None:
    # What I would tell of before that stays where it happened, which I do not know.
    facts = [
        fact(10, T, "noticed", None, subjects=[ALICE], participants=[ALICE], place=None),
        spoke(11, T + 10, BOB, ALICE, "Hello.", CAFE),
        entered(12, T + 60, ALICE, CAFE, PARK),
    ]
    assert _episodes(facts, 1) == [
        ("None", 10, set[object]()),
        (str(CAFE), 11, {str(BOB)}),
        (str(PARK), 12, set[object]()),
    ]

"""The lost-record rules (S-9b, `scale_losses.py`, #923): a real seat over nine days holds them all, and each planted
loss is named by its rule, with the case that S-9 alone answers `merged`."""

from __future__ import annotations

import asyncio
from collections.abc import Generator, Sequence
from contextlib import contextmanager

import pytest
from memory_fixtures import ALICE, BOB, CAFE, CAROL, DAY, PARK, alice_identity, arrived, spoke
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EventId
from scale_checks import seat_losses, unjudged_rules
from scale_harness import SeatResult
from scale_losses import Losses, Perceived, Rule

from mineworld_cognition.forgetting.consolidate import ConsolidateParameters
from mineworld_cognition.memory.explain import explain
from mineworld_cognition.memory.home import MemoryHome, SeatView
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.retention.absorb import absorb
from mineworld_cognition.memory.retention.registry import PolicyRegistry
from mineworld_cognition.memory.retention.selection import MemoryPolicyChoice, resolve

DAYS = 9
KEEPSAKES = 2
PARAMETERS = {"keepsakes": KEEPSAKES, "l1_weeks": 1}


def _day(day: int) -> list[PerceivedEvent]:
    """Six facts: I arrive, Bob speaks to me, I answer, Bob and Carol speak beside me, I leave, I walk about."""
    first, at = 1 + day * 6, day * DAY + 9 * 3600
    return [
        arrived(first, at, ALICE, CAFE),
        spoke(first + 1, at + 60, BOB, ALICE, "Morning.", CAFE),
        spoke(first + 2, at + 90, ALICE, BOB, "Coffee?", CAFE),
        spoke(first + 3, at + 120, BOB, CAROL, "Hello.", CAFE),
        arrived(first + 4, at + 3600, ALICE, PARK),
        arrived(first + 5, at + 3700, BOB, PARK),
    ]


@contextmanager
def _lived(
    skipped: frozenset[int] = frozenset(), days: Sequence[int] = range(DAYS), forced: int = 0
) -> Generator[tuple[SeatView, Perceived]]:
    """Alice's days, absorbed as the harness does it; the ids of `skipped` were perceived and never reach memory."""
    choice = MemoryPolicyChoice.model_validate(
        {"policy": "consolidate", "parameters": PARAMETERS, "store_bound_mib": 20}
    )
    identity = alice_identity()
    retention = resolve(choice, PolicyRegistry.installed(), seat=identity.seat)
    perceived = Perceived(ALICE, ConsolidateParameters.model_validate(PARAMETERS))
    with MemoryHome.open(":memory:", identity.world_instance) as home:
        view = home.seat(identity)
        for day in days:
            facts = _day(day)
            reached = [one for one in facts if int(one.id) not in skipped]
            report = asyncio.run(absorb(view, reached, reached[-1].id, retention))
            perceived.add(facts)
            for one in report.passes:
                perceived.passed(one.trigger, one.forced)
        perceived.forced += forced
        yield view, perceived


@pytest.fixture
def seat() -> Generator[tuple[SeatView, Perceived]]:
    with _lived() as lived:
        yield lived


def _messages(losses: Losses) -> list[str]:
    return seat_losses(SeatResult("alice", 0, 0, 0, 0, 0, None, losses=losses))


def _lose(view: SeatView, event: EventId) -> None:
    with view.transaction():
        view.release([event_key(event)])


def test_a_sound_seat_loses_nothing(seat: tuple[SeatView, Perceived]) -> None:
    view, perceived = seat
    found = perceived.losses(view)
    assert found.recent == Rule(6)  # the last day: its first fact brought the last pass
    assert found.keepsakes == Rule(KEEPSAKES)  # Bob's first two lines; Carol only spoke beside me
    assert found.episodes.looked_at >= DAYS and not found.episodes.broken
    # One week back from the last pass, at the ninth day's first fact: days 1 to 8, eight times six facts.
    assert found.covered == Rule(48)
    assert _messages(found) == []


def test_a_lost_recent_record_is_named_though_s9_reads_it_as_merged(
    seat: tuple[SeatView, Perceived],
) -> None:
    view, perceived = seat
    lost = _day(DAYS - 1)[3].id
    _lose(view, lost)
    assert explain(view, lost, frozenset({lost})).kind == "merged"
    assert _messages(perceived.losses(view)) == [f"S-9b alice: recent, 1 of 6 lost: {lost}"]


def test_a_lost_keepsake_is_named(seat: tuple[SeatView, Perceived]) -> None:
    view, perceived = seat
    lost = _day(0)[1].id
    _lose(view, lost)
    assert _messages(perceived.losses(view)) == [f"S-9b alice: keepsakes, 1 of 2 lost: {lost}"]


def test_a_forced_pass_leaves_two_rules_unjudged_and_says_so() -> None:
    # The host's bound may remove an episode or a kept line early.
    with _lived(forced=1) as (view, perceived), _lived() as (other, sound):
        forced, judged = perceived.losses(view), sound.losses(other)
    assert forced.covered is None and forced.keepsakes is None
    assert _messages(forced) == []
    seats = [
        SeatResult(name, 0, 0, 0, 0, 0, None, losses=one)
        for name, one in (("a", forced), ("b", judged))
    ]
    assert unjudged_rules(seats) == []
    alone = unjudged_rules(seats[:1])
    assert len(alone) == 2 and all("INCONCLUSIVE, judged for nobody" in one for one in alone)
    assert unjudged_rules([]) == []


@pytest.mark.parametrize("place", range(6))
def test_a_fact_that_never_entered_memory_is_named_wherever_it_lay(place: int) -> None:
    """Inside an episode its count is too small; at an edge the range shrinks, and the fact lies in no episode."""
    lost = _day(5)[place].id
    with _lived(frozenset({int(lost)})) as (view, perceived):
        found = perceived.losses(view)
    assert found.covered is not None
    assert found.episodes.broken or found.covered.broken == (lost,)
    assert _messages(found)


def test_a_stream_begun_late_reads_a_sound_memory_as_broken(
    seat: tuple[SeatView, Perceived],
) -> None:
    # Why `Perceived` must see the stream from its first fact.
    view, whole = seat
    late = Perceived(ALICE, whole.parameters)
    late.add([one for day in range(4, DAYS) for one in _day(day)])
    assert late.losses(view).episodes.broken


def test_a_rule_that_looked_at_nothing_never_passes() -> None:
    messages = _messages(Losses(Rule(0), Rule(0), Rule(0), Rule(0)))
    assert len(messages) == 4 and all("INCONCLUSIVE" in one for one in messages)

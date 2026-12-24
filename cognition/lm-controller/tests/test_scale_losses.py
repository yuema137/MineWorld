"""The lost-record rules (S-9b, `scale_losses.py`, #923): a real seat over nine days holds them all, and each planted
loss is named by its rule, with the case that S-9 alone answers `merged`."""

from __future__ import annotations

import asyncio
from collections.abc import Generator

import pytest
from memory_fixtures import ALICE, BOB, CAFE, CAROL, DAY, PARK, alice_identity, arrived, spoke
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EventId
from scale_checks import seat_losses
from scale_harness import SeatResult
from scale_losses import Losses, Perceived, Rule

from mineworld_cognition.memory.explain import explain
from mineworld_cognition.memory.home import MemoryHome, SeatView
from mineworld_cognition.memory.records import event_key
from mineworld_cognition.memory.retention.absorb import absorb
from mineworld_cognition.memory.retention.registry import PolicyRegistry
from mineworld_cognition.memory.retention.selection import MemoryPolicyChoice, resolve

DAYS = 9
KEEPSAKES = 2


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


@pytest.fixture
def seat() -> Generator[tuple[SeatView, Perceived]]:
    choice = MemoryPolicyChoice.model_validate(
        {"policy": "consolidate", "parameters": {"keepsakes": KEEPSAKES}, "store_bound_mib": 20}
    )
    identity = alice_identity()
    retention = resolve(choice, PolicyRegistry.installed(), seat=identity.seat)
    perceived = Perceived(ALICE, KEEPSAKES)
    with MemoryHome.open(":memory:", identity.world_instance) as home:
        view = home.seat(identity)
        for day in range(DAYS):
            facts = _day(day)
            report = asyncio.run(absorb(view, facts, facts[-1].id, retention))
            perceived.add(facts)
            for one in report.passes:
                perceived.passed(one.trigger, one.forced)
        yield view, perceived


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
    # The host's bound may remove one, so after a forced pass this rule does not judge.
    perceived.forced = 1
    assert _messages(perceived.losses(view)) == []


def test_a_fact_that_never_entered_memory_is_named(seat: tuple[SeatView, Perceived]) -> None:
    view, perceived = seat
    with view.transaction() as db:
        db.execute(
            "UPDATE episodes SET records = records - 1 WHERE seat = ? AND episode = 1",
            (view.seat_id,),
        )
    (message,) = _messages(perceived.losses(view))
    assert message.startswith("S-9b alice: episodes, 1 of ") and "episode 1: " in message


def test_a_rule_that_looked_at_nothing_never_passes() -> None:
    messages = _messages(Losses(Rule(0), Rule(0), Rule(0)))
    assert len(messages) == 3 and all("INCONCLUSIVE" in one for one in messages)

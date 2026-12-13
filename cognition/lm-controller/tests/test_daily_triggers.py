"""The daily-life triggers as state-transition tables (`pr-lm-daily-life.md` C2: D-LDL-4, D-LDL-5; acceptance A-3).

Each case is a frozen situation at a literal instant, and the expected trigger is written out. `controller.daily` is
pure in world time, so a sequence of observations is a sequence of calls; nothing here runs a seat.
"""

from __future__ import annotations

from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import EntityId, EventId
from pydantic import ValidationError

from mineworld_cognition.config import ControllerConfig
from mineworld_cognition.controller import daily
from mineworld_cognition.controller.daily import DailyState
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.situation import (
    CurrentPart,
    Feeling,
    Place,
    Situation,
)
from mineworld_cognition.controller.triggers import Pending

ALICE = EntityId("7000000001")
CAFE = EntityId("5000000001")
PARK = EntityId("5000000002")
FLATS = EntityId("5000000009")
H = 3600
DAY = 86_400
CONFIG = ControllerConfig()
TSV = Path(__file__).resolve().parents[2] / "motivated" / "data" / "atus-a3-2025.tsv"

WALK = CurrentPart(label="walk", place=PARK, since=14 * H, until=18 * H, here=False)
HOME_PART = CurrentPart(label="home", place=FLATS, since=18 * H, until=29 * H + 1800, here=False)
PLACES = (
    Place(label="The Daily Bean", entity=CAFE),
    Place(label="the Park", entity=PARK),
    Place(label="my home", entity=FLATS),
)


def _situation(
    at: int,
    *,
    part: CurrentPart | None = None,
    asleep: bool = False,
    walking: bool = False,
    hungry: bool = True,
    place: str = "The Daily Bean",
) -> Situation:
    return Situation(
        me="Alice",
        place=place,
        at=at,
        present=(),
        talk_to=(),
        offers=(),
        places=PLACES,
        walking=walking,
        feelings=(Feeling(need="hunger", word="peckish"),) if hungry else (),
        asleep_since=at - 60 if asleep else None,
        home=PLACES[2],
        now_part=part,
    )


def _observation(at: int, *, sleep: bool = True, where: EntityId = CAFE) -> Observation:
    offers: list[dict[str, Any]] = []
    if sleep:
        offers.append(
            {
                "action_type": "sleep",
                "target": None,
                "available": False,
                "unavailable_reason": {"system": {"code": "permission-denied", "detail": None}},
                "requirement": {
                    "place": "any",
                    "within_range": None,
                    "requires_line_of_access": False,
                    "requires_target_available": False,
                },
            }
        )
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": at,
            "self_location": {
                "place": {"entity": where, "entity_type": "place"},
                "local": None,
                "facing": None,
            },
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": offers,
        }
    )


def _offered(
    state: DailyState | None,
    situation: Situation,
    *,
    config: ControllerConfig = CONFIG,
    sleep: bool = True,
    where: EntityId = CAFE,
    pending: Pending | None = None,
) -> tuple[DailyState, Trigger | None]:
    slot = Pending() if pending is None else pending
    after = daily.offer(
        state,
        situation,
        _observation(situation.at, sleep=sleep, where=where),
        config,
        slot,
        event=EventId("9"),
        received_at=0.0,
    )
    waiting = slot.take_waiting()
    return after, None if waiting is None else waiting.trigger


def _kind(
    state: DailyState | None,
    situation: Situation,
    *,
    config: ControllerConfig = CONFIG,
    sleep: bool = True,
) -> str | None:
    _, trigger = _offered(state, situation, config=config, sleep=sleep)
    return None if trigger is None else trigger.kind


def _seen(
    at: int,
    *,
    part_since: int | None = None,
    night_asked_at: int | None = None,
    meals_asked: tuple[int, ...] = (),
) -> DailyState:
    """A state as of a consult at `at`: nothing new is due from it but what the case sets."""
    return DailyState(
        last_consult_at=at,
        part_since=part_since,
        night_asked_at=night_asked_at,
        meals_asked=meals_asked,
    )


# ── part ──────────────────────────────────────────────────────────────────────────────────────────


def test_a_part_is_asked_when_it_begins_away_from_its_place_and_only_then() -> None:
    before = _seen(14 * H - 30, part_since=6 * H, meals_asked=(12 * H,))
    state, trigger = _offered(before, _situation(14 * H, part=WALK, hungry=False))
    assert trigger is not None and trigger.kind == "part"
    assert trigger.words == "My day moves on: walk at the Park until 18:00."
    assert state.part_since == 14 * H
    assert _kind(state, _situation(14 * H + 30, part=WALK, hungry=False)) is None


def test_a_part_that_begins_while_i_am_there_asleep_or_walking_is_marked_and_never_asked_later() -> (
    None
):
    before = _seen(14 * H - 30, part_since=6 * H)
    there = WALK.model_copy(update={"here": True})
    for situation in (
        _situation(14 * H, part=there, hungry=False),
        _situation(14 * H, part=WALK, asleep=True, hungry=False),
        _situation(14 * H, part=WALK, walking=True, hungry=False),
    ):
        state, trigger = _offered(before, situation)
        assert trigger is None and state.part_since == 14 * H
        assert _kind(state, _situation(14 * H + 30, part=WALK, hungry=False)) is None


def test_the_first_observation_asks_the_part_only_when_i_am_away() -> None:
    assert _kind(None, _situation(15 * H, part=WALK, hungry=False)) == "part"
    there = WALK.model_copy(update={"here": True})
    state, trigger = _offered(None, _situation(15 * H, part=there, hungry=False))
    assert trigger is None and state.last_consult_at == 15 * H and state.part_since == 14 * H


# ── night ─────────────────────────────────────────────────────────────────────────────────────────


def test_the_night_is_asked_at_its_start_then_every_reconsider_minutes_while_awake() -> None:
    state = _seen(21 * H, meals_asked=(18 * H,))
    seen: list[tuple[int, str | None]] = []
    for at in (
        21 * H + 59 * 60,
        22 * H,
        22 * H + 30 * 60,
        23 * H - 1,
        23 * H,
        29 * H + 59 * 60,
        30 * H,
    ):
        state = state.model_copy(update={"last_consult_at": at})
        state, trigger = _offered(state, _situation(at, hungry=False))
        seen.append((at, None if trigger is None else trigger.kind))
        if trigger is not None:
            assert trigger.words.startswith("I notice the time: ")
    assert seen == [
        (21 * H + 59 * 60, None),
        (22 * H, "night"),
        (22 * H + 30 * 60, None),
        (23 * H - 1, None),
        (23 * H, "night"),
        (29 * H + 59 * 60, "night"),
        (30 * H, None),
    ]


def test_a_new_night_is_asked_even_soon_after_a_late_ask_of_the_last_one() -> None:
    asked_late = _seen(22 * H + 1, night_asked_at=DAY + 5 * H + 59 * 60)
    assert _kind(asked_late, _situation(DAY + 22 * H, hungry=False)) == "night"


def test_a_night_window_that_does_not_wrap_midnight() -> None:
    config = ControllerConfig(night_from="01:00", night_until="05:00")
    assert _kind(_seen(0), _situation(H - 1, hungry=False), config=config) is None
    assert _kind(_seen(0), _situation(H, hungry=False), config=config) == "night"
    assert _kind(_seen(0), _situation(5 * H, hungry=False), config=config) is None


def test_the_night_is_not_asked_asleep_walking_or_in_a_world_without_sleep() -> None:
    at = 22 * H
    assert _kind(_seen(at), _situation(at, asleep=True, hungry=False)) is None
    assert _kind(_seen(at), _situation(at, walking=True, hungry=False)) is None
    assert _kind(_seen(at), _situation(at, hungry=False), sleep=False) is None


# ── meal ──────────────────────────────────────────────────────────────────────────────────────────


def test_a_meal_time_is_asked_once_inside_its_window() -> None:
    state = _seen(7 * H)
    kinds: list[str | None] = []
    for at in (8 * H - 1, 8 * H, 8 * H + 30 * 60, 9 * H, 12 * H + 59 * 60, 13 * H):
        state = state.model_copy(update={"last_consult_at": at})
        state, trigger = _offered(state, _situation(at), sleep=False)
        kinds.append(None if trigger is None else trigger.kind)
    assert kinds == [None, "meal", None, None, "meal", None]
    assert state.meals_asked == (8 * H, 12 * H)


def test_a_meal_window_a_resume_jumped_over_is_not_asked_late_and_the_next_day_s_is() -> None:
    assert _kind(_seen(9 * H + 5 * 60), _situation(9 * H + 5 * 60), sleep=False) is None
    yesterday = _seen(DAY + 7 * H, meals_asked=(8 * H, 12 * H, 18 * H))
    assert _kind(yesterday, _situation(DAY + 8 * H), sleep=False) == "meal"


def test_a_meal_is_not_asked_asleep_walking_or_in_a_world_without_hunger() -> None:
    at = 12 * H
    assert _kind(_seen(at), _situation(at, asleep=True), sleep=False) is None
    assert _kind(_seen(at), _situation(at, walking=True), sleep=False) is None
    assert _kind(_seen(at), _situation(at, hungry=False), sleep=False) is None


# ── idle ──────────────────────────────────────────────────────────────────────────────────────────


def test_idle_is_asked_after_reconsider_minutes_without_a_consult_away_from_my_routine() -> None:
    quiet = _seen(15 * H, part_since=14 * H)
    assert _kind(quiet, _situation(16 * H - 1, part=WALK, hungry=False), sleep=False) is None
    state, trigger = _offered(quiet, _situation(16 * H, part=WALK, hungry=False), sleep=False)
    assert trigger is not None and trigger.kind == "idle"
    assert trigger.words == "I notice the time: 16:00."
    assert _kind(state, _situation(16 * H + 30 * 60, part=WALK, hungry=False), sleep=False) is None
    consulted = daily.consulted(state, 16 * H + 50 * 60)
    assert (
        _kind(consulted, _situation(17 * H + 30 * 60, part=WALK, hungry=False), sleep=False) is None
    )


def test_idle_is_never_asked_at_my_routine_s_place_or_without_an_agenda() -> None:
    there = WALK.model_copy(update={"here": True})
    quiet = _seen(10 * H, part_since=14 * H)
    assert _kind(quiet, _situation(16 * H, part=there, hungry=False), sleep=False) is None
    assert _kind(quiet, _situation(16 * H, hungry=False), sleep=False) is None


# ── reached ───────────────────────────────────────────────────────────────────────────────────────


def _walk_to(place: EntityId) -> ActionRequest:
    return ActionRequest.model_validate(
        {
            "actor": ALICE,
            "action_type": "walk-to",
            "target": None,
            "payload": {
                "action_type": "walk-to",
                "payload": {
                    "to": {
                        "place": {
                            "place": {"entity": place, "entity_type": "place"},
                            "local": None,
                            "facing": None,
                        }
                    }
                },
            },
        }
    )


def test_reached_fires_when_the_walk_a_go_started_ends_with_where_it_ended() -> None:
    armed = daily.armed(_seen(18 * H), _walk_to(FLATS))
    assert armed.walk_to == FLATS
    at = 18 * H + 10 * 60
    walking, trigger = _offered(armed, _situation(at, walking=True, hungry=False), sleep=False)
    assert trigger is None and walking.walk_to == FLATS
    home = _situation(at + 30, hungry=False, place="my home")
    state, trigger = _offered(walking, home, sleep=False, where=FLATS)
    assert trigger is not None and trigger.kind == "reached"
    assert trigger.words == "I have arrived at my home."
    assert state.walk_to is None
    assert _kind(state, _situation(at + 60, hungry=False, place="my home"), sleep=False) is None
    _, stopped = _offered(walking, _situation(at + 30, hungry=False, place="the Park"), where=PARK)
    assert stopped is not None and stopped.words == "I stopped walking at the Park."


def test_only_a_walk_to_arms_reached_and_a_walk_ended_asleep_is_not_asked() -> None:
    sleep = _walk_to(FLATS).model_copy(update={"action_type": "sleep"})
    assert daily.armed(_seen(0), sleep).walk_to is None
    armed = daily.armed(_seen(18 * H), _walk_to(FLATS))
    state, trigger = _offered(armed, _situation(19 * H, asleep=True, hungry=False), sleep=False)
    assert trigger is None and state.walk_to is None


# ── one consult per instant, the pending slot ─────────────────────────────────────────────────────


def test_at_18_00_the_part_is_offered_and_the_meal_is_marked_asked() -> None:
    before = _seen(18 * H - 30, part_since=14 * H)
    state, trigger = _offered(before, _situation(18 * H, part=HOME_PART))
    assert trigger is not None and trigger.kind == "part"
    assert state.meals_asked == (18 * H,)
    assert _kind(state, _situation(18 * H + 30, part=HOME_PART)) is None


def test_precedence_is_reached_part_night_meal_idle() -> None:
    assert daily.PRECEDENCE == ("reached", "part", "night", "meal", "idle")
    armed = daily.armed(_seen(17 * H, part_since=6 * H), _walk_to(PARK))
    assert (
        _kind(armed, _situation(22 * H, part=WALK.model_copy(update={"since": 22 * H})))
        == "reached"
    )


@pytest.mark.parametrize("kind", ["part", "night", "meal", "idle", "reached"])
def test_a_waiting_upcoming_or_spoken_to_is_never_displaced_by_a_daily_trigger(kind: str) -> None:
    for waiting_kind, speaker in (("upcoming", None), ("spoken_to", EntityId("5"))):
        slot = Pending()
        slot.offer(
            Trigger(event=EventId("1"), kind=waiting_kind, speaker=speaker, words=""),  # type: ignore[arg-type]
            1,
            0.0,
        )
        slot.offer(Trigger(event=EventId("2"), kind=kind, speaker=None, words="x"), 2, 0.0)  # type: ignore[arg-type]
        kept = slot.take_waiting()
        assert kept is not None and kept.trigger.kind == waiting_kind
        assert slot.superseded == 1


def test_a_daily_trigger_still_replaces_a_waiting_feeling_as_any_newer_trigger_does() -> None:
    slot = Pending()
    slot.offer(Trigger(event=EventId("1"), kind="feeling", speaker=None, words="f"), 1, 0.0)
    slot.offer(Trigger(event=EventId("2"), kind="night", speaker=None, words="n"), 2, 0.0)
    kept = slot.take_waiting()
    assert kept is not None and kept.trigger.kind == "night"


def test_switched_off_nothing_is_offered() -> None:
    off = ControllerConfig(daily_life=False)
    before = _seen(0, part_since=6 * H)
    assert (
        _kind(
            before, _situation(22 * H, part=WALK.model_copy(update={"since": 22 * H})), config=off
        )
        is None
    )


# ── D-LDL-5: defaults from their sources, and bounds ──────────────────────────────────────────────


def _atus_row(name: str) -> list[int]:
    for line in TSV.read_text(encoding="utf-8").splitlines():
        cells = line.split("\t")
        if cells[0] == name:
            return [int(cell) for cell in cells[1:]]
    raise AssertionError(f"{name} is not a row of {TSV}")


def test_the_meal_times_are_the_eating_row_s_strict_local_maxima_above_its_mean() -> None:
    row = _atus_row("eating-and-drinking")
    assert len(row) == 24
    mean = sum(row) / len(row)
    peaks = [
        f"{hour:02d}:00"
        for hour, share in enumerate(row)
        if share > row[hour - 1] and share > row[(hour + 1) % 24] and share > mean
    ]
    assert peaks == list(CONFIG.meal_times) == ["08:00", "12:00", "18:00"]


def test_the_night_is_the_rule_controller_s_night() -> None:
    # `cognition/rule-controller/src/needs.rs` `Night::default`: 22:00 to 06:00 (ARC-286), from ATUS A-3's sleeping
    # row, whose share first reaches 471 per mille at 22:00.
    assert (CONFIG.night_from, CONFIG.night_until) == ("22:00", "06:00")
    assert _atus_row("sleeping")[22] == 471
    needs = Path(__file__).resolve().parents[2] / "rule-controller" / "src" / "needs.rs"
    source = needs.read_text(encoding="utf-8")
    assert "from: ClockTime(22 * 60)" in source and "until: ClockTime(6 * 60)" in source


@pytest.mark.parametrize(
    "fields",
    [
        {"reconsider_minutes": 0},
        {"reconsider_minutes": 14},
        {"reconsider_minutes": 481},
        {"night_from": "24:00"},
        {"night_until": "6:00"},
        {"meal_times": ["08:00", "12:60"]},
        {"night_from": "23:00", "night_until": "23:00"},
    ],
)
def test_a_daily_setting_out_of_bounds_is_refused_by_name(fields: dict[str, Any]) -> None:
    with pytest.raises(ValidationError) as refused:
        ControllerConfig.model_validate(fields)
    assert any(name in str(refused.value) for name in fields)

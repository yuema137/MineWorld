"""The thinking rhythm as state-transition tables (`pr-lm-daily-life.md` r4, C2; acceptance A-3).

Each case is a frozen situation at a literal instant, and the expected trigger is written out. `controller.daily` is
pure in world time, so a sequence of observations is a sequence of calls; nothing here runs a seat. Body feedback
(`feeling`) is `triggers.feeling_due`'s, tested here where r4 relies on it: every word change of hunger and tiredness
is a consult, and a rhythm trigger never displaces one.
"""

from __future__ import annotations

import hashlib

import pytest
from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId
from pydantic import ValidationError

from mineworld_cognition.config import ControllerConfig
from mineworld_cognition.controller import daily
from mineworld_cognition.controller.daily import DailyState
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.situation import CurrentPart, Feeling, Place, Situation
from mineworld_cognition.controller.triggers import Felt, Pending, feeling_due

ALICE = EntityId("7000000001")
CAFE = EntityId("5000000001")
PARK = EntityId("5000000002")
FLATS = EntityId("5000000009")
H = 3600
M = 60
CONFIG = ControllerConfig(think_every_minutes=60)
"""With the interim rhythm on, as r4 had it by default; off by default since MT-2 (ARC-398)."""
WALK = CurrentPart(label="walk", place=PARK, since=14 * H, until=18 * H, here=True)
PLACES = (
    Place(label="The Daily Bean", entity=CAFE),
    Place(label="the Park", entity=PARK),
    Place(label="my home", entity=FLATS),
)


def _situation(
    at: int,
    *,
    asleep: bool = False,
    walking: bool = False,
    place: str = "the Park",
    part: CurrentPart | None = WALK,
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
        feelings=(Feeling(need="hunger", word="peckish"),),
        asleep_since=at - 60 if asleep else None,
        home=PLACES[2],
        now_part=part,
    )


def _observation(at: int, where: EntityId = PARK) -> Observation:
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
            "affordances": [],
        }
    )


SEAT = EntityKey("alice")


def _phase(seat: str, period_s: int) -> int:
    """The phase as audit-emergence §7.1 specifies it, worked here from the formula: sha256 of "rhythm:<seat>"."""
    return int.from_bytes(hashlib.sha256(f"rhythm:{seat}".encode()).digest()[:8], "big") % period_s


def _offered(
    state: DailyState | None,
    situation: Situation,
    *,
    config: ControllerConfig = CONFIG,
    where: EntityId = PARK,
) -> tuple[DailyState, Trigger | None]:
    slot = Pending()
    after = daily.offer(
        state,
        situation,
        _observation(situation.at, where),
        config,
        slot,
        seat=SEAT,
        event=EventId("9"),
        received_at=0.0,
    )
    waiting = slot.take_waiting()
    return after, None if waiting is None else waiting.trigger


def _quiet(at: int) -> DailyState:
    """A state as of a consult at `at`, the walk part already seen."""
    return DailyState(last_consult_at=at, part_since=WALK.since)


def _kind(
    state: DailyState | None, situation: Situation, *, config: ControllerConfig = CONFIG
) -> str | None:
    _, trigger = _offered(state, situation, config=config)
    return None if trigger is None else trigger.kind


# ── rhythm ────────────────────────────────────────────────────────────────────────────────────────


def test_an_awake_person_thinks_every_period_without_a_consult_from_a_seeded_phase() -> None:
    assert CONFIG.think_every_minutes == 60
    period = 60 * M
    phase = _phase("alice", period)
    assert 0 <= phase < period
    first = 14 * H + period - phase
    state, trigger = _offered(None, _situation(14 * H))
    assert trigger is None and state.last_consult_at == 14 * H - phase
    seen: list[tuple[int, str | None]] = []
    for at in (first - 1, first, first + 30 * M, first + period - 1, first + period):
        state, trigger = _offered(state, _situation(at))
        seen.append((at, None if trigger is None else trigger.kind))
        if trigger is not None:
            hours, minutes = at % 86_400 // H, at % H // M
            assert trigger.words == f"Time has passed; it is now {hours:02d}:{minutes:02d}."
    assert seen == [
        (first - 1, None),
        (first, "rhythm"),
        (first + 30 * M, None),
        (first + period - 1, None),
        (first + period, "rhythm"),
    ]


def test_seats_have_different_phases() -> None:
    period = 60 * M
    phases = {daily.phase_s(EntityKey(seat), period) for seat in ("alice", "bob", "carol", "erin")}
    assert phases == {_phase(seat, period) for seat in ("alice", "bob", "carol", "erin")}
    assert len(phases) > 1


def test_any_consult_restarts_the_rhythm() -> None:
    state = daily.consulted(_quiet(14 * H), 14 * H + 40 * M)
    assert _kind(state, _situation(15 * H)) is None
    assert _kind(state, _situation(15 * H + 40 * M)) == "rhythm"


def test_no_rhythm_while_asleep_and_the_clock_alone_names_no_meal_or_night() -> None:
    quiet = _quiet(21 * H)
    for at in (22 * H, 23 * H, 32 * H):
        assert _kind(quiet, _situation(at, asleep=True)) is None
    for at in (8 * H, 12 * H, 18 * H, 22 * H):
        _, trigger = _offered(_quiet(at - H), _situation(at))
        assert trigger is not None and trigger.kind == "rhythm"
        assert "meal" not in trigger.words and "night" not in trigger.words


def test_the_rhythm_holds_walking_at_my_part_and_without_any_routine() -> None:
    quiet = _quiet(10 * H)
    assert _kind(quiet, _situation(11 * H, walking=True)) == "rhythm"
    assert _kind(quiet, _situation(11 * H, part=None)) == "rhythm"


@pytest.mark.parametrize("minutes", [30, 120])
def test_the_sweep_periods_change_only_the_period(minutes: int) -> None:
    config = ControllerConfig(think_every_minutes=minutes)
    quiet = _quiet(0)
    assert _kind(quiet, _situation(minutes * M - 1), config=config) is None
    assert _kind(quiet, _situation(minutes * M), config=config) == "rhythm"


def test_a_period_out_of_bounds_is_refused_by_name() -> None:
    for minutes in (14, 241):
        with pytest.raises(ValidationError) as refused:
            ControllerConfig.model_validate({"think_every_minutes": minutes})
        assert "think_every_minutes" in str(refused.value)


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
    armed = daily.armed(_quiet(18 * H), _walk_to(FLATS))
    assert armed.walk_to == FLATS
    at = 18 * H + 5 * M
    walking, trigger = _offered(armed, _situation(at, walking=True))
    assert trigger is None and walking.walk_to == FLATS
    state, trigger = _offered(walking, _situation(at + 30, place="my home"), where=FLATS)
    assert trigger is not None and trigger.kind == "reached"
    assert trigger.words == "I have arrived at my home."
    assert state.walk_to is None and state.last_consult_at == at + 30
    _, stopped = _offered(walking, _situation(at + 30, place="The Daily Bean"), where=CAFE)
    assert stopped is not None and stopped.words == "I stopped walking at The Daily Bean."


def test_only_a_walk_to_arms_reached_and_a_walk_ended_asleep_is_not_asked() -> None:
    sleep = _walk_to(FLATS).model_copy(update={"action_type": "sleep"})
    assert daily.armed(_quiet(0), sleep).walk_to is None
    armed = daily.armed(_quiet(19 * H), _walk_to(FLATS))
    state, trigger = _offered(armed, _situation(19 * H + 60, asleep=True))
    assert trigger is None and state.walk_to is None


def test_reached_outranks_the_rhythm_at_one_instant() -> None:
    armed = daily.armed(_quiet(17 * H), _walk_to(PARK))
    state, trigger = _offered(armed, _situation(18 * H))
    assert trigger is not None and trigger.kind == "reached"
    assert state.last_consult_at == 18 * H


def test_switched_off_nothing_is_offered() -> None:
    off = ControllerConfig(daily_life=False)
    armed = daily.armed(_quiet(0), _walk_to(PARK))
    assert _kind(armed, _situation(18 * H), config=off) is None


# ── the pending slot, and body feedback ───────────────────────────────────────────────────────────


@pytest.mark.parametrize("kind", ["rhythm", "reached"])
@pytest.mark.parametrize("waiting_kind", ["upcoming", "spoken_to", "feeling"])
def test_a_waiting_upcoming_spoken_to_or_feeling_is_never_displaced_by_a_rhythm_trigger(
    kind: str, waiting_kind: str
) -> None:
    slot = Pending()
    speaker = "5" if waiting_kind == "spoken_to" else None
    first = {"event": "1", "kind": waiting_kind, "speaker": speaker, "words": "w"}
    slot.offer(Trigger.model_validate(first), 1, 0.0)
    slot.offer(
        Trigger.model_validate({"event": "2", "kind": kind, "speaker": None, "words": "x"}), 2, 0.0
    )
    kept = slot.take_waiting()
    assert kept is not None and kept.trigger.kind == waiting_kind
    assert slot.superseded == 1


def test_a_rhythm_trigger_still_replaces_a_waiting_greeting() -> None:
    slot = Pending()
    slot.offer(Trigger(event=EventId("1"), kind="arrived", speaker=EntityId("5"), words=""), 1, 0.0)
    slot.offer(Trigger(event=EventId("2"), kind="rhythm", speaker=None, words="t"), 2, 0.0)
    kept = slot.take_waiting()
    assert kept is not None and kept.trigger.kind == "rhythm"


TIREDNESS = ("ok", "sleepy", "tired", "exhausted")
HUNGER = ("ok", "peckish", "hungry", "famished")
"""Market Town's need words (`configure/needs.yaml`, `systems/needs/src/level.rs`)."""


def test_every_word_change_of_hunger_and_tiredness_is_a_feeling_consult_and_none_while_asleep() -> (
    None
):
    last = Felt(pairs=(("hunger", "ok"), ("tiredness", "ok")), asleep=False)
    for need, scale in (("tiredness", TIREDNESS), ("hunger", HUNGER)):
        words = dict(last.pairs)
        for word in (*scale[1:], *reversed(scale[:-1])):
            words[need] = word
            now = Felt(pairs=tuple(words.items()), asleep=False)
            assert feeling_due(now, last) == f"I notice how I feel: {need}: {word}.", (need, word)
            last = now
    assert feeling_due(last, last) is None
    asleep = Felt(pairs=(("hunger", "famished"), ("tiredness", "exhausted")), asleep=True)
    assert feeling_due(asleep, last) is None
    awake = Felt(pairs=asleep.pairs, asleep=False)
    assert feeling_due(awake, asleep) == "I notice that I am awake again."


# ── agenda: my own commitment's time comes (r5, operator 2026-12-13) ──────────────────────────────


HOME_PART = CurrentPart(label="home", place=FLATS, since=18 * H, until=29 * H + 30 * M, here=False)


def test_a_new_part_of_my_agenda_is_a_consult_there_or_not_and_the_first_observation_is_only_a_baseline() -> (
    None
):
    state, trigger = _offered(None, _situation(17 * H, part=WALK))
    assert trigger is None and state.part_since == WALK.since
    state, trigger = _offered(state, _situation(18 * H, part=HOME_PART))
    assert trigger is not None and trigger.kind == "agenda"
    assert trigger.words == "My day moves on: home at my home until 05:30."
    assert _kind(state, _situation(18 * H + 30, part=HOME_PART)) is None
    there = HOME_PART.model_copy(update={"here": True})
    _, trigger = _offered(
        DailyState(last_consult_at=17 * H, part_since=WALK.since), _situation(18 * H, part=there)
    )
    assert trigger is not None and trigger.kind == "agenda"


def test_a_part_that_begins_while_i_sleep_is_marked_seen_and_not_asked_on_waking() -> None:
    before = DailyState(last_consult_at=17 * H + 30 * M, part_since=WALK.since)
    state, trigger = _offered(before, _situation(18 * H, part=HOME_PART, asleep=True))
    assert trigger is None and state.part_since == HOME_PART.since
    assert _kind(state, _situation(18 * H + 60, part=HOME_PART)) is None


def test_reached_outranks_agenda_and_agenda_outranks_the_rhythm() -> None:
    assert daily.PRECEDENCE == ("reached", "agenda", "rhythm")
    quiet = DailyState(last_consult_at=16 * H, part_since=WALK.since)
    state, trigger = _offered(quiet, _situation(18 * H, part=HOME_PART))
    assert trigger is not None and trigger.kind == "agenda" and state.last_consult_at == 18 * H


# ── the rhythm is interim and can be off (r5) ─────────────────────────────────────────────────────


def test_a_rhythm_of_zero_is_the_default_and_the_other_consults_stay() -> None:
    off = ControllerConfig()
    assert off.think_every_minutes == 0
    quiet = DailyState(last_consult_at=0, part_since=WALK.since)
    assert _kind(quiet, _situation(20 * H), config=off) is None
    assert _kind(quiet, _situation(20 * H, part=HOME_PART), config=off) == "agenda"
    armed = daily.armed(quiet, _walk_to(PARK))
    assert _kind(armed, _situation(20 * H), config=off) == "reached"
    assert daily.phase_s(SEAT, 0) == 0

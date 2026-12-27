"""`view.py` shows my needs and who is asleep, over the recorded needs fixtures (S35 N-e, AC-Ne-3).

The needs observations are the repository's own recordings (`tests/fixtures/observations/needs/`, `SOURCE.md`), read
here as raw JSON. Expected values are read from those files, never from `disclosed.py`'s output. A pack-free
observation shows neither line.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from pathlib import Path
from types import SimpleNamespace
from typing import Any, cast

import pytest
from mineworld_sdk import offers
from mineworld_sdk.reconnect import NotConnected
from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import EntityId
from recorded import NAMES, component, decoded, entity, observation
from support import run

from mineworld_agent.handle import Handle
from mineworld_agent.models import AsleepLine, Refused, SleepArgs
from mineworld_agent.player import SLEEP, Player, PlayerConfig
from mineworld_agent.refs import RefTable
from mineworld_agent.view import Rendered, render

NEEDS = Path(__file__).resolve().parents[3] / "tests" / "fixtures" / "observations" / "needs"

type Raw = dict[str, Any]


def needs_raw(name: str) -> Raw:
    value: Raw = json.loads((NEEDS / f"{name}.json").read_text(encoding="utf-8"))
    return value


def rendered_of(value: Raw) -> tuple[Any, RefTable]:
    refs = RefTable()
    return render(decoded(value), refs, 1, True), refs


def expected_needs(value: Raw, who: str) -> list[tuple[str, str, int]]:
    record = component(entity(value, who), "needs")
    return [(need, word, record[need]) for need, word in record["words"].items()]


@pytest.mark.parametrize("name", ["market-town-night", "commute-late"])
def test_my_needs_are_the_words_and_levels_the_file_holds(name: str) -> None:
    value = needs_raw(name)
    rendered, _ = rendered_of(value)
    assert rendered.me.needs is not None
    shown = [(line.need, line.word, line.level) for line in rendered.me.needs.needs]
    assert shown == expected_needs(value, value["observer"])
    assert shown, "the recording discloses at least one need"


def test_a_felt_hunger_record_is_read_in_the_feeling_s_word() -> None:
    """ARC-401: the level (950) would be `famished`; the world says the person feels `hungry`. `felt_hunger` rides in
    the record beside `hunger`, and everything the view shows still reads."""
    value = needs_raw("felt-hunger")
    record = component(entity(value, value["observer"]), "needs")
    assert (record["hunger"], record["felt_hunger"]) == (950, 650)
    rendered, _ = rendered_of(value)
    assert rendered.me.needs is not None
    assert [(line.need, line.word) for line in rendered.me.needs.needs] == [
        ("hunger", "hungry"),
        ("tiredness", "exhausted"),
    ]
    assert [(line.state, line.word) for line in rendered.me.needs.felt] == [
        ("hunger", "hungry"),
        ("tiredness", "exhausted"),
    ]
    reserve = rendered.me.needs.food_energy
    assert reserve is not None
    assert (reserve.available_kcal, reserve.capacity_kcal) == (100, 2000)


def test_the_sleeper_sees_its_own_alarm() -> None:
    value = needs_raw("market-town-night")
    record = component(entity(value, value["observer"]), "asleep")
    assert record["asleep"] is True and record["alarm"] is not None
    rendered, _ = rendered_of(value)
    assert rendered.me.asleep == AsleepLine(since=record["since"], alarm=record["alarm"])


def test_someone_who_sleeps_nearby_is_shown_without_an_alarm() -> None:
    value = needs_raw("commute-sleeper")
    sleeper = next(e["id"] for e in value["entities"] if component(e, "asleep") is not None)
    assert sleeper != value["observer"]
    record = component(entity(value, sleeper), "asleep")
    assert "alarm" not in record
    rendered, refs = rendered_of(value)
    line = next(p for p in rendered.people if p.ref == refs.ref(sleeper))
    assert line.asleep == AsleepLine(since=record["since"], alarm=None)


def test_the_observer_of_the_sleeper_recording_shows_its_own_needs() -> None:
    value = needs_raw("commute-sleeper")
    rendered, _ = rendered_of(value)
    assert rendered.me.needs is not None
    shown = [(line.need, line.word) for line in rendered.me.needs.needs]
    assert shown == [(need, word) for need, word, _ in expected_needs(value, value["observer"])]
    assert rendered.me.asleep is None


@pytest.mark.parametrize("name", NAMES)
def test_a_pack_free_observation_shows_neither_line(name: str) -> None:
    rendered = render(observation(name), RefTable(), 1, True)
    assert rendered.me.needs is None
    assert rendered.me.asleep is None
    assert all(person.asleep is None for person in rendered.people)


def test_a_word_that_is_not_an_identifier_is_skipped_not_fatal() -> None:
    value = needs_raw("market-town-night")
    observer = value["observer"]
    record = component(entity(value, observer), "needs")
    record["words"]["hunger"] = "Not A Word"
    rendered, _ = rendered_of(value)
    assert rendered.me.needs is not None
    shown = [line.need for line in rendered.me.needs.needs]
    assert "hunger" not in shown
    assert "tiredness" in shown


# ── AC-Ne-4: the agent's `sleep` submits the request the SDK builds for the offer ───────────────────

HANDLE = "0" * 31 + "1"


@dataclass
class ScriptedHandle:
    """A seat with one recorded observation: enough of `Handle` for an act to be built and sent. A send records
    the request and answers nothing (the connection is between seats), so the answer is what the library makes
    of an unanswered request; nothing else of the seat is used."""

    rendered_: Rendered
    sent: list[ActionRequest] = field(default_factory=list[ActionRequest])
    lost: None = None
    pacer: None = None
    last_at: int | None = None
    seat: SimpleNamespace = field(
        default_factory=lambda: SimpleNamespace(
            clock=None, welcome=SimpleNamespace(world=SimpleNamespace(time_scale=1, paused=False))
        )
    )

    def touch(self) -> None:
        return None

    def rendered(self) -> Rendered:
        return self.rendered_

    async def send(self, request: ActionRequest) -> None:
        self.sent.append(request)
        raise NotConnected()


def scripted(observation: Observation) -> tuple[Player, ScriptedHandle]:
    player = Player(PlayerConfig(server="ws://127.0.0.1:1/ws"), Invite("mwagent-scripted"))
    handle = ScriptedHandle(rendered_=render(observation, RefTable(), 1, True))
    player._handles[HANDLE] = cast(Handle, handle)  # pyright: ignore[reportPrivateUsage]
    return player, handle


def test_sleep_submits_the_request_the_sdk_builds_for_the_offer() -> None:
    observation = decoded(needs_raw("commute-late"))
    assert any(a.action_type == SLEEP and a.available for a in observation.affordances)
    player, handle = scripted(observation)
    answer = run(player.sleep(SleepArgs(handle=HANDLE, minutes=480)), timeout_s=30)
    assert handle.sent == [offers.request(observation, SLEEP, target=None, payload={"for": 480})]
    assert getattr(answer.outcome, "code", None) != "not_offered"


@pytest.mark.parametrize(
    "observation",
    [observation("market-town-start"), decoded(needs_raw("market-town-night"))],
    ids=["no-sleep-offer", "sleep-offered-unavailable"],
)
def test_sleep_with_no_offer_is_the_library_not_offered_refusal(observation: Observation) -> None:
    player, handle = scripted(observation)
    answer = run(player.sleep(SleepArgs(handle=HANDLE, minutes=480)), timeout_s=30)
    assert answer.outcome == Refused(code="not_offered")
    assert handle.sent == []


def _with_needs_record(schema: int, food_energy: Raw | None, model: str = "food-energy") -> Raw:
    """market-town-night with the observer's `needs` record restated as a schema-`schema` record (ARC-370)."""
    value = needs_raw("market-town-night")
    me = entity(value, value["observer"])
    for record in me["components"]:
        if record["component_type"] == "needs":
            record["schema_version"] = schema
            record["payload"]["hunger_model"] = model
            record["payload"]["food_energy"] = food_energy
    return value


RESERVE = {
    "unit": "kcal",
    "available_kcal": 1500,
    "capacity_kcal": 2000,
    "use_kcal_per_world_day": 2000,
    "bar": {"value": 750, "maximum": 1000},
    "replaces_need": "hunger",
}


def test_a_food_energy_record_adds_my_reserve_in_kcal() -> None:
    rendered, _ = rendered_of(_with_needs_record(2, RESERVE))
    assert rendered.me.needs is not None
    reserve = rendered.me.needs.food_energy
    assert reserve is not None
    assert (reserve.available_kcal, reserve.capacity_kcal, reserve.use_kcal_per_world_day) == (
        1500,
        2000,
        2000,
    )
    assert [line.need for line in rendered.me.needs.needs] == ["hunger", "tiredness"]


def test_a_unitless_or_schema_1_record_has_no_reserve() -> None:
    rendered, _ = rendered_of(needs_raw("market-town-night"))
    assert rendered.me.needs is not None and rendered.me.needs.food_energy is None
    rendered, _ = rendered_of(_with_needs_record(2, None, model="unitless"))
    assert rendered.me.needs is not None and rendered.me.needs.food_energy is None


@pytest.mark.parametrize(
    "broken",
    [
        {"available_kcal": 1500.5},
        {"available_kcal": -1},
        {"available_kcal": True},
        {"available_kcal": 2001},
        {"capacity_kcal": "2000"},
        {"unit": "kJ"},
        {"use_kcal_per_world_day": None},
    ],
)
def test_a_malformed_reserve_reads_as_nothing(broken: Raw) -> None:
    rendered, _ = rendered_of(_with_needs_record(2, {**RESERVE, **broken}))
    assert rendered.me.needs is not None and rendered.me.needs.food_energy is None


def test_an_unknown_needs_schema_is_not_read() -> None:
    rendered, _ = rendered_of(_with_needs_record(4, RESERVE))
    assert rendered.me.needs is None


def test_a_schema_3_record_reads_as_schema_2() -> None:
    """Schema 3 (ARC-375) is schema 2 plus `portions` on a kind's entry."""
    rendered, _ = rendered_of(_with_needs_record(3, RESERVE))
    assert rendered.me.needs is not None and rendered.me.needs.food_energy is not None


def _with_opened(opened: Any) -> Raw:  # noqa: ANN401 (a pack's raw JSON)
    """market-town-night with an `opened-units` record (ARC-375) beside the observer's holdings."""
    value = needs_raw("market-town-night")
    me = entity(value, value["observer"])
    me["components"].append(
        {
            "component_type": "opened-units",
            "entity": value["observer"],
            "payload": {"opened": opened},
            "schema_version": 1,
        }
    )
    return value


APPLE = {"entity": "19", "entity_type": "item"}


def test_a_started_food_shows_its_portions_left_beside_its_count() -> None:
    rendered, refs = rendered_of(_with_opened([{"item": APPLE, "left": 2, "of": 3}]))
    held = {line.item: line for line in rendered.me.holdings}
    apple = held[refs.ref(EntityId("19"))]
    assert apple.count == 1, "the opened unit is one of the count"
    assert apple.opened is not None and (apple.opened.left, apple.opened.of) == (2, 3)
    assert all(line.opened is None for line in held.values() if line is not apple)


@pytest.mark.parametrize(
    "opened",
    [
        [{"item": APPLE, "left": 3, "of": 3}],
        [{"item": APPLE, "left": 0, "of": 3}],
        [{"item": APPLE, "left": True, "of": 3}],
        [{"item": APPLE, "left": 1, "of": 100_001}],
        "not a list",
    ],
)
def test_a_malformed_opened_record_adds_nothing_and_changes_no_count(opened: Any) -> None:  # noqa: ANN401
    plain, _ = rendered_of(needs_raw("market-town-night"))
    rendered, _ = rendered_of(_with_opened(opened))
    assert rendered.me.holdings == plain.me.holdings


def test_felt_lists_of_every_own_record_are_passed_on_and_others_are_not() -> None:
    """PS-1 D-PS1-3 (T-10, M-13): every `felt` entry of my own records, any pack's, in record order, with the
    server's words per locale; a `felt` list in somebody else's record is not mine."""
    value = needs_raw("commute-late")
    me = value["observer"]
    felt_entry = {
        "state": "stress",
        "word": "tense",
        "band": 1,
        "bands": 3,
        "texts": {
            "en": {"state": "stress", "word": "tense"},
            "zh_Hans": {"state": "压力", "word": "紧张"},
        },
    }
    own = entity(value, me)["components"]
    own.append(
        {
            "component_type": "affect",
            "entity": me,
            "payload": {"felt": [felt_entry]},
            "schema_version": 1,
        }
    )
    other = next(e for e in value["entities"] if e["id"] != me)
    other["components"].append(
        {
            "component_type": "affect",
            "entity": other["id"],
            "payload": {"felt": [dict(felt_entry, word="calm")]},
            "schema_version": 1,
        }
    )
    rendered, _ = rendered_of(value)
    assert rendered.me.needs is not None
    felt = [
        (line.state, line.word, line.texts["zh_Hans"].word.text) for line in rendered.me.needs.felt
    ]
    assert ("stress", "tense", "紧张") in felt
    assert all(word != "calm" for _, word, _ in felt)

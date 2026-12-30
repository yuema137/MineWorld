"""The LM seat reads how it feels and who is asleep (S35 N-e, AC-Ne-5).

The observations are the repository's recordings (`tests/fixtures/observations/needs/`, `SOURCE.md`), read as raw
JSON. The expected words and the `HH:MM` times are read from those files, or are the hand-written values of
`SOURCE.md`. A world without the needs and sleep packs renders byte-identically: `test_controller_choice.py` holds
that golden (`tests/fixtures/prompt_request.json`), and it runs unchanged.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from memory_fixtures import open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityKey, EventId

from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

NEEDS = Path(__file__).resolve().parents[3] / "tests" / "fixtures" / "observations" / "needs"
SEAT = EntityKey("seat")


def recorded(name: str) -> dict[str, Any]:
    value: dict[str, Any] = json.loads((NEEDS / f"{name}.json").read_text(encoding="utf-8"))
    return value


def component(raw: dict[str, Any], entity: str, kind: str) -> Any:  # noqa: ANN401 (a pack's raw JSON)
    found = next(e for e in raw["entities"] if e["id"] == entity)
    return next((c["payload"] for c in found["components"] if c["component_type"] == kind), None)


def user_text(raw: dict[str, Any]) -> str:
    observation = Observation.model_validate(raw)
    situation = Situation.of(observation, NameBook.load(open_view()))
    trigger = Trigger(event=EventId("9"), kind="arrived", speaker=None, words="")
    request = build_request(SEAT, Persona(), situation, MemorySection(lines=()), trigger, ())
    return request.messages[1].text


def feel_line(raw: dict[str, Any]) -> str:
    """The line from the file: the `felt` list's English words where the recording has one (PS-1), else the
    `words` map (a recording made before PS-1)."""
    record = component(raw, raw["observer"], "needs")
    felt: list[dict[str, Any]] = record.get("felt") or []
    if felt:
        pairs = [
            f"{entry['texts']['en']['state']}: {entry['texts']['en']['word']}" for entry in felt
        ]
    else:
        pairs = [f"{need}: {word}" for need, word in record["words"].items()]
    return "How I feel: " + "; ".join(pairs)


def test_a_sleeper_at_night_feels_and_says_when_she_fell_asleep_and_when_the_alarm_rings() -> None:
    raw = recorded("market-town-night")
    text = user_text(raw)
    assert feel_line(raw) in text
    # SOURCE.md: asleep since 02:25 with the alarm at 09:11.
    assert "I am asleep since 02:25; my alarm is at 09:11.\n" in text
    assert text.index("How I feel: ") < text.index("I am asleep since ") < text.index("Offers:")


def test_an_employee_who_was_absent_feels_hungry_and_tired_and_is_not_asleep() -> None:
    raw = recorded("commute-late")
    text = user_text(raw)
    assert feel_line(raw) in text
    assert "famished" in text and "exhausted" in text
    assert "I am asleep" not in text


def test_a_sleeper_in_the_room_is_marked_asleep_and_the_observer_feels_his_own_needs() -> None:
    raw = recorded("commute-sleeper")
    sleeper = next(
        e["id"] for e in raw["entities"] if component(raw, e["id"], "asleep") is not None
    )
    assert component(raw, sleeper, "asleep")["asleep"] is True
    assert "alarm" not in component(raw, sleeper, "asleep")
    text = user_text(raw)
    people = next(line for line in text.splitlines() if line.startswith("People here: "))
    assert "(asleep)" in people
    assert feel_line(raw) in text
    assert "I am asleep" not in text, "the observer is awake; only another person is asleep"


def test_each_sleep_line_is_within_its_byte_bound_and_shows_no_entity_id() -> None:
    raw = recorded("market-town-night")
    text = user_text(raw)
    line = next(x for x in text.splitlines() if x.startswith("I am asleep since "))
    assert len(line.encode("utf-8")) <= 160
    assert raw["observer"] not in line.split()


def _food_energy(raw: dict[str, Any], schema: int, block: Any) -> dict[str, Any]:  # noqa: ANN401
    """The recording with my `needs` record restated as a schema-`schema` food-energy record (ARC-370)."""
    edited = json.loads(json.dumps(raw))
    me = next(e for e in edited["entities"] if e["id"] == edited["observer"])
    for record in me["components"]:
        if record["component_type"] == "needs":
            record["schema_version"] = schema
            record["payload"]["hunger_model"] = "food-energy"
            record["payload"]["food_energy"] = block
    return edited


RESERVE = {
    "unit": "kcal",
    "available_kcal": 1500,
    "capacity_kcal": 2000,
    "use_kcal_per_world_day": 2000,
    "bar": {"value": 750, "maximum": 1000},
    "replaces_need": "hunger",
}


def test_a_food_energy_seat_reads_its_reserve_in_one_bounded_line() -> None:
    text = user_text(_food_energy(recorded("market-town-night"), 2, RESERVE))
    line = "My food energy: 1500 of 2000 kcal; I use 2000 kcal a day."
    assert text.count(line) == 1, text
    assert len(line.encode("utf-8")) <= 160


def test_no_reserve_line_for_schema_1_an_unknown_schema_or_a_malformed_block() -> None:
    raw = recorded("market-town-night")
    for edited in [
        raw,
        _food_energy(raw, 4, RESERVE),
        _food_energy(raw, 2, {**RESERVE, "available_kcal": 2001}),
        _food_energy(raw, 2, {**RESERVE, "available_kcal": True}),
        _food_energy(raw, 2, {**RESERVE, "unit": "kJ"}),
    ]:
        assert "My food energy" not in user_text(edited)


def test_a_schema_3_record_reads_its_reserve_as_schema_2() -> None:
    """Schema 3 (ARC-375) is schema 2 plus `portions` on a kind's entry."""
    text = user_text(_food_energy(recorded("market-town-night"), 3, RESERVE))
    assert "My food energy: 1500 of 2000 kcal; I use 2000 kcal a day." in text


def test_a_felt_hunger_record_is_told_in_the_feeling_s_word() -> None:
    """ARC-401: the level (950) would be `famished`; the world says the person feels `hungry`. No number of the
    feeling reaches the prompt."""
    raw = recorded("felt-hunger")
    record = component(raw, raw["observer"], "needs")
    assert (record["hunger"], record["felt_hunger"]) == (950, 650)
    text = user_text(raw)
    assert "How I feel: Hunger: hungry; Tiredness: exhausted" in text
    assert "My food energy: 100 of 2000 kcal; I use 2000 kcal a day." in text
    assert "famished" not in text
    assert "650" not in text


def _opened(raw: dict[str, Any], opened: Any) -> dict[str, Any]:  # noqa: ANN401 (a pack's raw JSON)
    """The recording with an `opened-units` record (ARC-375) beside my holdings."""
    edited = json.loads(json.dumps(raw))
    me = next(e for e in edited["entities"] if e["id"] == edited["observer"])
    me["components"].append(
        {
            "component_type": "opened-units",
            "entity": edited["observer"],
            "payload": {"opened": opened},
            "schema_version": 1,
        }
    )
    return edited


APPLE = {"entity": "19", "entity_type": "item"}


def test_a_started_food_is_one_bounded_line_named_from_the_catalogue() -> None:
    raw = recorded("market-town-night")
    text = user_text(_opened(raw, [{"item": APPLE, "left": 2, "of": 3}]))
    line = "Food I have started: Apple (2 of 3 portions left)"
    assert text.count(line) == 1, text
    assert "Food I have started" not in user_text(raw)
    for broken in [
        [{"item": APPLE, "left": 3, "of": 3}],
        [{"item": APPLE, "left": True, "of": 3}],
        [{"item": {"entity": "99999", "entity_type": "item"}, "left": 1, "of": 2}],
    ]:
        assert "Food I have started" not in user_text(_opened(raw, broken))


WHY = "I may not moor here: the quay is not mine, and nobody of {0} has let me."


def refused(action: str, more: dict[str, Any] | None = None) -> dict[str, Any]:
    offer = {
        "action_type": action,
        "target": None,
        "available": False,
        "unavailable_reason": {"system": {"code": "not-my-quay", "detail": None}},
        "requirement": {
            "place": "any",
            "requires_line_of_access": False,
            "requires_target_available": False,
            "within_range": None,
        },
    }
    return {**offer, **(more or {})}


def test_a_refused_offer_that_says_why_is_one_line_about_the_place() -> None:
    """An action of no pack that ships: the reader goes by the form of the offer, not by its name (`ARC-416`)."""
    raw = recorded("commute-late")
    before = user_text(raw)
    words = {
        "text": WHY,
        "refs": [{"entity": {"id": raw["self_location"]["place"]["entity"], "as": "place"}}],
    }
    raw["affordances"] += [
        refused("moor", {"wording": words}),
        refused("moor-until", {"wording": words}),
        refused("anchor"),
        refused("sell", {"wording": {"text": "sell one net", "refs": []}, "payload": {"net": 1}}),
        refused(
            "wave",
            {
                "wording": {"text": "wave to the harbour master", "refs": []},
                "target": raw["self_location"]["place"]["entity"],
            },
        ),
        refused(
            "mend",
            {
                "wording": {"text": "mend the net", "refs": []},
                "available": True,
                "unavailable_reason": None,
            },
        ),
    ]
    after = user_text(raw).split("\n")
    added = [line for line in after if line not in before.split("\n")]
    assert len(added) == 1
    assert added[0].startswith("I may not moor here: the quay is not mine, and nobody of ")
    assert "{0}" not in added[0]
    place = next(i for i, line in enumerate(after) if line.startswith("Place: "))
    assert after.index(added[0]) == place + 1
    assert "\n".join(line for line in after if line != added[0]) == before

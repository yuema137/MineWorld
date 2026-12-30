"""What the page tells a person of their own state (`ARC-421`).

The sentences here are of packs that exist only in this file, about a shipyard: whatever a pack says is shown alike. The
observations are the repository's recordings, made before any pack said anything of this kind.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId

from mineworld_cognition.controller.choice import SocialChoice
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import OpenedFood, Person, Situation
from mineworld_cognition.controller.validate import End, Say, validate
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

RECORDED = Path(__file__).resolve().parents[3] / "tests" / "fixtures" / "observations" / "needs"
NIGHT, SLEEPER = "market-town-night", "commute-sleeper"
BOB, EVE = "9001", "9002"
FISH = "Talking to them scares the fish."


def _recorded(name: str = NIGHT) -> dict[str, Any]:
    value: dict[str, Any] = json.loads((RECORDED / f"{name}.json").read_text(encoding="utf-8"))
    return value


def _line(text: str, *refs: dict[str, Any], **more: object) -> dict[str, Any]:
    return {"words": {"text": text, "refs": list(refs), "rule": None}, **more}


def _told(raw: dict[str, Any], *lines: dict[str, Any], whom: str | None = None) -> dict[str, Any]:
    """The recording, with these sentences told to its observer about themself, or about `whom`."""
    told: dict[str, Any] = json.loads(json.dumps(raw))
    whom = whom or told["observer"]
    record = {"component_type": "own-state", "entity": whom, "schema_version": 1}
    person = next(e for e in told["entities"] if e["id"] == whom)
    person["components"].append(record | {"payload": list(lines)})
    return told


def _with(raw: dict[str, Any], person: str, *, in_reach: bool) -> dict[str, Any]:
    """The recording, with one more person beside me."""
    more: dict[str, Any] = json.loads(json.dumps(raw))
    me = next(e for e in more["entities"] if e["id"] == more["observer"])
    talk = next(offer for offer in more["affordances"] if offer["action_type"] == "talk")
    more["entities"].append({**me, "id": person, "components": []})
    more["affordances"].append(
        {
            **talk,
            "target": person,
            "available": in_reach,
            "unavailable_reason": None if in_reach else "too_far_away",
        }
    )
    return more


def _situation(raw: dict[str, Any]) -> Situation:
    return Situation.of(Observation.model_validate(raw), NameBook.load(open_view()))


def _page(raw: dict[str, Any]) -> str:
    return _shown(_situation(raw))


def _shown(situation: Situation) -> str:
    trigger = Trigger(event=EventId("9"), kind="arrived", speaker=None, words="")
    memory = MemorySection(lines=())
    request = build_request(EntityKey("seat"), Persona(), situation, memory, trigger, ())
    return request.messages[1].text


def _kind(raw: dict[str, Any]) -> tuple[str, str]:
    """A kind of the recording's catalogue: its id and its name."""
    for entity in raw["entities"]:
        for record in entity["components"]:
            if record["component_type"] == "item-catalogue":
                kind: dict[str, Any] = record["payload"]["kinds"][0]
                return str(kind["item"]["entity"]), str(kind["name"])
    raise AssertionError("the recording has a catalogue")


def test_each_sentence_is_a_line_of_its_own_in_the_order_told_with_its_names() -> None:
    raw = _recorded()
    kind, name = _kind(raw)
    dock = _line("In my dock: 2 of {0}.", {"kind": kind})
    tide = _line("The tide turns in {0}.", {"duration": 5400})
    lines = _page(_told(raw, _line("My hull is dry."), dock, tide)).splitlines()
    at = lines.index("My hull is dry.")
    assert lines[at + 1 : at + 3] == [
        f"In my dock: 2 of {name}.",
        "The tide turns in 1 hour 30 minutes.",
    ]


def test_they_stand_after_how_i_feel_and_before_my_sleep() -> None:
    raw = _told(_recorded(), _line("My hull is dry."))
    me = next(e for e in raw["entities"] if e["id"] == raw["observer"])
    asleep = {"since": 3600, "alarm": None}
    record = {"component_type": "asleep", "entity": raw["observer"], "schema_version": 1}
    me["components"].append(record | {"payload": asleep})
    lines = _page(raw).splitlines()
    feel = next(at for at, line in enumerate(lines) if line.startswith("How I feel: "))
    sleep = next(at for at, line in enumerate(lines) if line.startswith("I am asleep since "))
    assert feel < lines.index("My hull is dry.") < sleep


@pytest.mark.parametrize("name", [NIGHT, SLEEPER, "commute-late", "market-town-food-energy"])
def test_a_world_whose_packs_say_nothing_has_the_page_and_the_log_it_had(name: str) -> None:
    raw = _recorded(name)
    assert _page(_told(raw)) == _page(raw)
    logged = _situation(raw).model_dump(mode="json")
    assert "own_state" not in logged and "opened" not in logged


def test_a_sentence_about_others_is_shown_while_i_can_talk_to_one_of_them() -> None:
    line = _line(FISH, about=[BOB, EVE])
    near, far = (_with(_recorded(), BOB, in_reach=reach) for reach in (True, False))
    assert _page(_told(near, line)).splitlines().count(FISH) == 1
    assert FISH not in _page(_told(far, line))
    assert FISH not in _page(_told(near, _line(FISH, about=[EVE])))


def test_what_somebody_else_is_told_is_not_on_my_page() -> None:
    raw = _with(_recorded(), BOB, in_reach=True)
    assert "My hull is dry." not in _page(_told(raw, _line("My hull is dry."), whom=BOB))


def test_an_old_row_with_started_foods_still_reads() -> None:
    logged = _situation(_recorded()).model_dump(mode="json")
    logged["opened"] = [{"name": "Apple", "left": 2, "of": 3}]
    old = Situation.model_validate_json(json.dumps(logged))
    assert old.opened == (OpenedFood(name="Apple", left=2, of=3),)
    assert old.model_dump(mode="json") == logged


WAKES = "Talking to somebody asleep wakes them."


def _room(*sleepers: str, in_reach: bool = True) -> dict[str, Any]:
    """Bob and Eve beside me in the recording, those named asleep, and told of them what a world with the rule says."""
    raw = _recorded()
    for person in (BOB, EVE):
        raw = _with(raw, person, in_reach=in_reach)
        if person in sleepers:
            record = {"component_type": "asleep", "entity": person, "schema_version": 1}
            asleep = record | {"payload": {"asleep": True, "since": 3600}}
            raw["entities"][-1]["components"].append(asleep)
    return _told(raw, _line(WAKES, about=list(sleepers))) if sleepers else raw


def test_that_talk_wakes_is_said_once_however_many_sleep_and_only_of_those_i_can_talk_to() -> None:
    assert _page(_room(BOB, EVE)).splitlines().count(WAKES) == 1
    for page in (_page(_room()), _page(_room(BOB, in_reach=False))):
        assert WAKES not in page


def test_a_sleeper_is_marked_among_the_people_here_and_nowhere_else() -> None:
    """A second mark, on the lists of whom I can talk to, went with fewer people being woken who had asked for it."""
    raw = _room(BOB)
    names = {person.entity: person.label for person in _situation(raw).present}
    bob, eve = names[EntityId(BOB)], names[EntityId(EVE)]
    page = _page(raw)
    here, talk = (
        next(line for line in page.splitlines() if line.startswith(head)).removeprefix(head)
        for head in ("People here: ", "I can talk to: ")
    )
    assert f"{bob} (asleep)" in here.split(", ") and eve in here.split(", ")
    assert {bob, eve} <= set(talk.split(", "))
    assert f"{bob} (asleep)" not in page.replace(here, "")


def test_no_sleeper_is_marked_among_those_i_can_talk_to_when_a_line_ends() -> None:
    raw = _room(BOB)
    names = {person.entity: person.label for person in _situation(raw).present}
    bob, eve = names[EntityId(BOB)], names[EntityId(EVE)]
    after = _situation(raw).model_copy(update={"talk_to": (), "talk_after": (bob, eve)})
    assert f"When that line ends I can talk to: {bob}, {eve}" in _shown(after).splitlines()


def test_a_lighthouse_shows_its_sleeper_once_and_says_its_own_rule() -> None:
    """No bundled world: other people, another place, and a rule of a pack that exists only here."""
    song = "A song wakes whoever rests here."
    lighthouse = Situation(
        me="Ines",
        place="Lamp Room",
        at=7_200,
        present=(
            Person(label="Tomé", entity=EntityId(BOB), asleep=True, description="a grey coat"),
            Person(label="Old Kwame", entity=EntityId(EVE)),
        ),
        talk_to=("Old Kwame", "Tomé"),
        offers=(),
        own_state=(song,),
    )
    lines = _shown(lighthouse).splitlines()
    at = lines.index("People here: Tomé (a grey coat) (asleep), Old Kwame")
    assert lines[at + 1] == "I can talk to: Old Kwame, Tomé"
    assert lines.count(song) == 1 and sum("(asleep)" in line for line in lines) == 1


@pytest.mark.parametrize("act", ["say", "end"])
def test_a_sleeper_is_addressed_by_the_name_alone_or_with_the_mark_of_the_people_here(
    act: str,
) -> None:
    situation = _situation(_room(BOB))
    names = {person.entity: person.label for person in situation.present}
    bob, eve = names[EntityId(BOB)], names[EntityId(EVE)]
    situation = situation.model_copy(update={"end_with": (bob, eve)})

    def addressed(to: str) -> str | None:
        answer = SocialChoice.model_validate(
            {"act": act, "to": to, "words": "Wake up.", "offer": None, "recalls": []}
        )
        proposal = validate(answer, situation, MemorySection(lines=()))
        return str(proposal.to) if isinstance(proposal, Say | End) else None

    assert addressed(bob) == addressed(f"{bob} (asleep)") == BOB
    assert addressed(eve) == EVE
    assert addressed(f"{eve} (asleep)") is None, "nobody is shown by that name"


def test_somebody_who_bears_the_whole_marked_name_is_the_one_who_is_meant() -> None:
    vera = Person(label="Vera", entity=EntityId(BOB), asleep=True)
    other = Person(label="Vera (asleep)", entity=EntityId(EVE))
    for present in ((vera, other), (other, vera)):
        situation = _situation(_recorded()).model_copy(update={"present": present})
        assert situation.person_called("Vera (asleep)") == "Vera (asleep)"
        assert situation.person_called("Vera") == "Vera"
        assert situation.person_called("Nobody") == "Nobody"
        assert situation.person_called(None) is None

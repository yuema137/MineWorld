"""My home, my day now, and when `sleep-until` ends, in the LM seat's prompt (`pr-lm-daily-life.md` C1: D-LDL-1 to
D-LDL-3, acceptance A-1 and A-2).

Every observation is a frozen production-shaped literal: round 1's 22:00 shape (Market Town, Alice at the café, her
home The Flats among or outside `ways`), never built by the module under test. Every expected line is written out.
"""

from __future__ import annotations

from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import ALICE, CAFE, PARK, open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, JsonValue

from mineworld_cognition.backend.model import Completion, Usage
from mineworld_cognition.controller.choice import ContentFailure, parse_choice
from mineworld_cognition.controller.intent import build
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.said import identifier_in
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.controller.validate import Go, validate
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

FLATS = EntityId("5000000009")
SEAT = EntityKey("alice")
NIGHT = 22 * 3600
"""22:00 on day 0, round 1's first exhausted prompt."""
MORNING = 31 * 3600
"""07:00 on day 1: sleep's `morning_after` at the default `morning_minute`."""


def _way(place: EntityId) -> dict[str, Any]:
    return {"place": {"entity": place, "entity_type": "place"}, "doors": 1, "length": 1_340}


def _record(component: str, payload: object, schema: int = 1) -> dict[str, Any]:
    return {
        "entity": ALICE,
        "component_type": component,
        "schema_version": schema,
        "payload": payload,
    }


def _entity(
    entity: EntityId, kind: str, name: str | None, extra: list[dict[str, Any]]
) -> dict[str, Any]:
    named = (
        []
        if name is None
        else [
            {
                "entity": entity,
                "component_type": "display-name",
                "schema_version": 1,
                "payload": {"name": name},
            }
        ]
    )
    return {
        "id": entity,
        "entity_type": kind,
        "location": None,
        "tags": [],
        "components": [*named, *extra],
    }


def _offer(action: str, payload: JsonValue, available: bool = True) -> dict[str, Any]:
    return {
        "action_type": action,
        "target": None,
        "available": available,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
        "payload": payload,
    }


AGENDA = {
    "place": {"entity": PARK, "entity_type": "place"},
    "label": "walk",
    "since": 14 * 3600,
    "until": 18 * 3600,
}


def _observation(
    *,
    at: int = NIGHT,
    where: EntityId = CAFE,
    home: object = None,
    home_schema: int = 1,
    agenda: object = None,
    home_in_ways: bool = False,
    flats_named: str | None = None,
    extra_places: list[dict[str, Any]] | None = None,
    extra_ways: list[dict[str, Any]] | None = None,
    affordances: list[dict[str, Any]] | None = None,
) -> Observation:
    ways = [_way(CAFE), _way(PARK), *([_way(FLATS)] if home_in_ways else []), *(extra_ways or [])]
    mine: list[dict[str, Any]] = [_record("ways", ways)]
    if home is not None:
        mine.append(_record("home", home, home_schema))
    if agenda is not None:
        mine.append(_record("agenda", agenda))
    places = [
        _entity(CAFE, "place", "The Daily Bean", []),
        _entity(PARK, "place", "the Park", []),
        *([] if flats_named is None else [_entity(FLATS, "place", flats_named, [])]),
        *(extra_places or []),
    ]
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": at,
            "self_location": {
                "place": {"entity": where, "entity_type": "place"},
                "local": None,
                "facing": None,
            },
            "entities": [_entity(ALICE, "person", "Alice", mine), *places],
            "relations": [],
            "events": [],
            "affordances": affordances or [_offer("walk-to", None)],
        }
    )


MY_HOME = {"place": {"entity": FLATS, "entity_type": "place"}}


def _situation(observation: Observation) -> Situation:
    return Situation.of(observation, NameBook.load(open_view()))


def _user(situation: Situation) -> str:
    request = build_request(
        SEAT,
        Persona(),
        situation,
        MemorySection(lines=()),
        Trigger(event=EventId("9"), kind="upcoming", speaker=None, words=""),
        (),
    )
    return request.messages[1].text


def _go(label: str, situation: Situation) -> Go | ContentFailure:
    text = (
        '{"act": "go", "to": null, "words": "", "offer": null, "recalls": [], "place": "'
        + label
        + '", "amount": null}'
    )
    choice = parse_choice(
        Completion(
            text=text,
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=True),
        )
    )
    assert not isinstance(choice, ContentFailure)
    proposal = validate(choice, situation, MemorySection(lines=()))
    assert isinstance(proposal, Go | ContentFailure)
    return proposal


def test_how_fast_my_own_steps_may_go_is_not_on_my_page() -> None:
    """`gait` says it since `ARC-431`, for whoever steers by keys; what a model reads stays the same."""
    pages = []
    for gait in ({"speed_mm_s": 900}, {"speed_mm_s": 900, "fastest_mm_s": 1350}):
        observation = _observation(home=MY_HOME, agenda=AGENDA).model_dump(mode="json")
        observation["entities"][0]["components"].append(_record("gait", gait))
        pages.append(_user(_situation(Observation.model_validate(observation))))
    assert pages[0] == pages[1]


# ── The kind of each place in the list (ARC-281) ──────────────────────────────────────────────────


def _kinds(named: dict[str, str], tags: dict[str, list[str]], home: str | None = None) -> Situation:
    """A person who can walk to each place of `tags`, and knows the names in `named`."""
    ways = [{**_way(EntityId(place)), "tags": each} for place, each in tags.items()]
    mine = [_record("ways", ways)]
    if home is not None:
        mine.append(_record("home", {"place": {"entity": home, "entity_type": "place"}}))
    observation = _observation(where=EntityId("999")).model_dump(mode="json")
    known = [_entity(EntityId(place), "place", name, []) for place, name in named.items()]
    observation["entities"] = [_entity(ALICE, "person", "Alice", mine), *known]
    return _situation(Observation.model_validate(observation))


SHOP = ["public", "shop", "store"]


def test_a_place_i_know_by_name_is_listed_with_its_kind() -> None:
    """A name alone tells nothing to somebody who has never been there."""
    tags = {"51": SHOP, "52": ["park", "public"], "53": [], "54": [], "55": SHOP}
    situation = _kinds({"51": "Everyday Mart", "53": "Old Mill", "55": "The Flats"}, tags, "55")
    line = (
        "Everyday Mart (public/shop/store), park/public, Old Mill, somewhere, The Flats (my home)"
    )
    assert f"Places I can walk to: {line}\n" in _user(situation)
    assert situation.places[0].label == "Everyday Mart"


def test_the_place_i_stand_in_is_listed_with_its_kind_too() -> None:
    """`ways` leaves it out; it is listed when my next part is here."""
    raw = _observation(agenda=AGENDA | {"place": {"entity": CAFE, "entity_type": "place"}})
    observation = raw.model_dump(mode="json")
    mine = observation["entities"][0]["components"]
    ways = next(record for record in mine if record["component_type"] == "ways")
    ways["payload"] = [_way(PARK)]
    agenda = next(record for record in mine if record["component_type"] == "agenda")
    agenda["payload"]["next"] = agenda["payload"] | {"from": NIGHT + 3600}
    observation["entities"][1]["tags"] = ["cafe", "public"]
    situation = _situation(Observation.model_validate(observation))
    assert "the Park, The Daily Bean (cafe/public)\n" in _user(situation)


def test_two_places_of_one_name_are_told_apart_and_each_has_its_kind() -> None:
    situation = _kinds({"51": "Corner", "52": "Corner"}, {"51": SHOP, "52": ["cafe"]})
    assert "Places I can walk to: Corner (public/shop/store), Corner (2) (cafe)\n" in _user(
        situation
    )
    assert _go("Corner (2)", situation) == Go(kind="go", place=EntityId("52"), recalls=())


@pytest.mark.parametrize("answer", ["Everyday Mart", "Everyday Mart (public/shop/store)"])
def test_an_answer_may_name_a_place_with_or_without_its_kind(answer: str) -> None:
    situation = _kinds({"51": "Everyday Mart"}, {"51": SHOP})
    assert _go(answer, situation) == Go(kind="go", place=EntityId("51"), recalls=())
    assert isinstance(_go("public/shop/store", situation), ContentFailure)


def test_an_answer_that_is_one_places_label_goes_there_though_it_reads_like_another_with_its_kind() -> (
    None
):
    situation = _kinds({"51": "Corner", "52": "Corner (cafe)"}, {"51": ["cafe"], "52": []})
    assert _go("Corner (cafe)", situation) == Go(kind="go", place=EntityId("52"), recalls=())


def test_the_kind_beside_a_name_is_not_something_to_say() -> None:
    situation = _kinds({"51": "Everyday Mart"}, {"51": SHOP})
    assert identifier_in("I am off to public/shop/store.", situation) == "public/shop/store"
    assert identifier_in("I am off to Everyday Mart, the shop.", situation) is None


@pytest.mark.parametrize("tags", [["cafe"], ["Tea Room", "Open"], [f"tag-{n}" for n in range(20)]])
def test_a_kind_in_its_brackets_is_not_something_to_say(tags: list[str]) -> None:
    """Whatever it looks like: one tag, tags with capitals and spaces, and a kind that is cut."""
    situation = _kinds({"51": "Corner"}, {"51": tags})
    (corner,) = (place for place in situation.places if place.entity == "51")
    assert identifier_in(f"Meet me at {corner.listed}.", situation) == f"({corner.kind})"
    assert identifier_in(f"Meet me at {corner.listed.upper()}.", situation) == f"({corner.kind})"
    assert identifier_in("Meet me at Corner, the cafe.", situation) is None
    assert identifier_in(corner.listed, situation, heard=corner.listed) is None


def test_a_name_that_holds_brackets_may_be_said_though_another_place_has_that_kind() -> None:
    situation = _kinds({"51": "Corner", "52": "Corner (cafe)"}, {"51": ["cafe"], "52": []})
    assert identifier_in("Meet me at Corner (cafe).", situation) is None
    # The same when I stand in the place of that name, and it is not in the list.
    apart = _kinds({"51": "Corner"}, {"51": ["cafe"]}).model_copy(update={"place": "Corner (cafe)"})
    assert identifier_in("Meet me at Corner (cafe).", apart) is None


def test_a_long_kind_is_cut_as_a_name_is() -> None:
    """At 60 characters, beside a name and as the label of a place without one, which is then listed once."""
    tags = [f"tag-{n}" for n in range(20)]
    cut = "/".join(tags)[:60]
    named, unnamed = _kinds({"51": "Corner"}, {"51": tags, "52": tags}).places
    assert (named.listed, unnamed.listed) == (f"Corner ({cut})", cut)


def test_a_place_without_a_kind_is_logged_as_before() -> None:
    (place,) = _kinds({"51": "Old Mill"}, {"51": []}).places
    assert place.model_dump(mode="json") == {"label": "Old Mill", "entity": "51"}


def test_the_kinds_of_as_many_places_as_the_world_lists_stay_small() -> None:
    """movement lists at most 32 places: 20 characters each, for a shop in Market Town."""
    tags = {str(100 + n): SHOP for n in range(32)}
    named = {place: f"Everyday Mart {place}" for place in tags}
    with_kinds, without = _kinds(named, tags), _kinds(named, {place: [] for place in tags})
    assert len(_user(with_kinds)) - len(_user(without)) == 32 * 20


# ── D-LDL-1: my home ──────────────────────────────────────────────────────────────────────────────


def test_an_unnamed_home_outside_ways_is_appended_as_my_home_and_a_go_to_it_walks_there() -> None:
    observation = _observation(home=MY_HOME)
    situation = _situation(observation)
    user = _user(situation)
    assert "MY DAY\nNow: 22:00\nMy home: my home.\n" in user
    assert "Places I can walk to: The Daily Bean, the Park, my home" in user
    proposal = _go("my home", situation)
    assert proposal == Go(kind="go", place=FLATS, recalls=())
    assert isinstance(proposal, Go)
    request = build(proposal, observation)
    assert request is not None
    payload = request.model_dump(mode="json")["payload"]["payload"]
    assert payload["to"]["place"]["place"]["entity"] == FLATS


def test_a_named_home_among_ways_is_labelled_once_with_its_name() -> None:
    situation = _situation(_observation(home=MY_HOME, home_in_ways=True, flats_named="The Flats"))
    user = _user(situation)
    assert "My home: The Flats (my home)." in user
    assert "Places I can walk to: The Daily Bean, the Park, The Flats (my home)\n" in user
    assert _go("The Flats (my home)", situation) == Go(kind="go", place=FLATS, recalls=())
    assert _go("The Flats", situation) == Go(kind="go", place=FLATS, recalls=())


def test_a_place_perceived_as_literally_my_home_is_made_unique_and_the_home_keeps_its_label() -> (
    None
):
    other = EntityId("5000000003")
    observation = _observation(
        home=MY_HOME, extra_places=[_entity(other, "place", "my home", [])], home_in_ways=True
    )
    mine = observation.entities[0].components[0]
    ways = mine.model_validate(_record("ways", [_way(other), _way(FLATS)]))
    observation.entities[0].components[0] = ways
    situation = _situation(observation)
    assert [(p.label, p.entity) for p in situation.places] == [
        ("my home (2)", other),
        ("my home", FLATS),
    ]
    assert _go("my home", situation) == Go(kind="go", place=FLATS, recalls=())


def test_at_home_the_place_line_names_it_as_my_home() -> None:
    situation = _situation(_observation(home=MY_HOME, where=FLATS, flats_named="The Flats"))
    assert "Place: The Flats (my home)\n" in _user(situation)


def test_a_home_record_that_does_not_read_renders_as_without_one() -> None:
    base = _user(_situation(_observation()))
    for home, schema in (
        ({"place": "5000000009"}, 1),
        ({"where": {"entity": FLATS}}, 1),
        (["5000000009"], 1),
        (MY_HOME, 2),
    ):
        situation = _situation(_observation(home=home, home_schema=schema))
        assert situation.home is None
        assert _user(situation) == base
    assert "My home" not in base and "My day now" not in base


# ── D-LDL-2: my day now ───────────────────────────────────────────────────────────────────────────


def test_the_part_in_force_is_stated_with_its_end_and_whether_i_am_there() -> None:
    away = _user(_situation(_observation(at=15 * 3600, agenda=AGENDA)))
    assert "Now: 15:00\nMy day now: walk at the Park until 18:00.\n" in away
    there = _user(_situation(_observation(at=15 * 3600, where=PARK, agenda=AGENDA)))
    assert "My day now: walk at the Park until 18:00. I am there.\n" in there


def test_the_part_s_place_outside_ways_is_walkable_while_i_am_away() -> None:
    far = EntityId("5000000004")
    agenda = {**AGENDA, "place": {"entity": far, "entity_type": "place"}}
    situation = _situation(_observation(at=15 * 3600, agenda=agenda))
    assert "My day now: walk at somewhere until 18:00." in _user(situation)
    assert _go("somewhere", situation) == Go(kind="go", place=far, recalls=())


def test_the_home_line_comes_before_the_part_and_the_part_names_the_home_label() -> None:
    agenda = {**AGENDA, "place": MY_HOME["place"], "label": "home"}
    user = _user(_situation(_observation(home=MY_HOME, agenda=agenda)))
    assert "Now: 22:00\nMy home: my home.\nMy day now: home at my home until 18:00.\n" in user


def test_an_agenda_that_does_not_read_states_no_part() -> None:
    for agenda in ({**AGENDA, "since": "14:00"}, {**AGENDA, "until": True}, {"label": "walk"}):
        situation = _situation(_observation(agenda=agenda))
        assert situation.now_part is None
        assert "My day now" not in _user(situation)


# ── D-LDL-3: sleep-until states its time ──────────────────────────────────────────────────────────


def test_a_complete_sleep_until_states_when_it_ends_and_a_malformed_one_does_not() -> None:
    offers = [
        _offer("walk-to", None),
        _offer("sleep-until", {"at": MORNING}),
        _offer("sleep-until", {"at": "07:00"}),
        _offer("sleep-until", {"at": True}),
        _offer("sleep-until", {}),
    ]
    user = _user(_situation(_observation(home=MY_HOME, affordances=offers)))
    assert (
        "Offers:\n1. sleep-until (until 07:00)\n2. sleep-until\n3. sleep-until\n4. sleep-until\n"
        in user
    )


def test_at_the_flats_sleep_is_an_act() -> None:
    offers = [
        _offer("walk-to", None),
        _offer("sleep", None),
        _offer("sleep-until", {"at": MORNING}),
    ]
    situation = _situation(_observation(home=MY_HOME, where=FLATS, affordances=offers))
    request = build_request(
        SEAT,
        Persona(),
        situation,
        MemorySection(lines=()),
        Trigger(event=EventId("9"), kind="upcoming", speaker=None, words=""),
        (),
    )
    schema: Any = request.output_schema
    assert "sleep" in schema["properties"]["act"]["enum"]
    away = _situation(_observation(home=MY_HOME, affordances=offers[:1]))
    assert "sleep" not in _schema_acts(away)


def _schema_acts(situation: Situation) -> list[str]:
    request = build_request(
        SEAT,
        Persona(),
        situation,
        MemorySection(lines=()),
        Trigger(event=EventId("9"), kind="upcoming", speaker=None, words=""),
        (),
    )
    schema: Any = request.output_schema
    return list(schema["properties"]["act"]["enum"])


# ── ARC-417: what I can do at the places that are mine ────────────────────────────────────────────────


def _mine(
    uses: dict[EntityId, list[str]], where: EntityId = CAFE, named: str | None = None
) -> Situation:
    """My home, The Flats, and the café and the park, with what the world says I can do there."""
    record = [
        {
            "place": {"entity": place, "entity_type": "place"},
            "uses": [{"action": None, "words": words} for words in said],
        }
        for place, said in uses.items()
    ]
    raw = _observation(home=MY_HOME, home_in_ways=True, where=where, flats_named=named).model_dump(
        mode="json"
    )
    raw["entities"][0]["components"].append(_record("place-uses", record))
    return _situation(Observation.model_validate(raw))


def _places(situation: Situation) -> str:
    return next(
        line.removeprefix("Places I can walk to: ")
        for line in _user(situation).splitlines()
        if line.startswith("Places I can walk to: ")
    )


def test_a_place_that_is_mine_says_what_i_can_do_there_in_the_packs_words() -> None:
    """After what #939 puts in the brackets, and alone where it puts nothing. No word of it is known here."""
    said = {CAFE: ["I mend shoes there", "I can hum there"], FLATS: ["I can juggle there"]}
    situation = _mine(said, named="The Flats")
    assert _places(situation) == (
        "The Daily Bean (I mend shoes there; I can hum there), the Park,"
        " The Flats (my home; I can juggle there)"
    )
    assert _places(_mine({FLATS: ["I can juggle there"]})).endswith(
        "the Park, my home (I can juggle there)"
    )


def test_the_uses_stand_behind_the_kind() -> None:
    raw = _observation(home=MY_HOME).model_dump(mode="json")
    raw["entities"][0]["components"] = [
        _record("ways", [{**_way(EntityId("51")), "tags": SHOP}]),
        _record(
            "place-uses",
            [
                {
                    "place": {"entity": "51", "entity_type": "place"},
                    "uses": [{"action": None, "words": "I can hum there"}],
                }
            ],
        ),
    ]
    raw["entities"].append(_entity(EntityId("51"), "place", "Everyday Mart", []))
    situation = _situation(Observation.model_validate(raw))
    assert _places(situation) == "Everyday Mart (public/shop/store; I can hum there)"


@pytest.mark.parametrize(
    ("answer", "place"),
    [
        ("The Flats", FLATS),
        ("The Flats (my home)", FLATS),
        ("The Flats (my home; I can juggle there)", FLATS),
        ("The Daily Bean", CAFE),
        ("The Daily Bean (I mend shoes there)", CAFE),
    ],
)
def test_an_answer_may_name_my_place_with_or_without_the_brackets(
    answer: str, place: EntityId
) -> None:
    said = {CAFE: ["I mend shoes there"], FLATS: ["I can juggle there"]}
    situation = _mine(said, where=PARK, named="The Flats")
    assert _go(answer, situation) == Go(kind="go", place=place, recalls=())
    assert isinstance(_go("I can juggle there", situation), ContentFailure)


def test_a_bare_name_is_the_place_that_is_called_so_before_it_is_my_home() -> None:
    other = EntityId("5000000077")
    situation = _situation(
        _observation(
            home=MY_HOME,
            home_in_ways=True,
            flats_named="The Flats",
            extra_places=[_entity(other, "place", "The Flats", [])],
            extra_ways=[_way(other)],
        )
    )
    assert _go("The Flats", situation) == Go(kind="go", place=other, recalls=())
    assert _go("The Flats (my home)", situation) == Go(kind="go", place=FLATS, recalls=())


def test_the_brackets_of_my_place_are_not_something_to_say_and_the_words_are() -> None:
    situation = _mine({FLATS: ["I can juggle there"]}, named="The Flats")
    beside = "(my home; I can juggle there)"
    assert identifier_in(f"Come to The Flats {beside}.", situation) == beside
    assert identifier_in("Come to The Flats. I can juggle there.", situation) is None


def test_the_controller_knows_no_use_of_any_place() -> None:
    """The words are the packs': a use written here would be a rule of one world in every world."""
    source = Path(__file__).parents[1] / "src"
    written = [
        path.name
        for path in sorted(source.rglob("*.py"))
        for words in ("sleep there", "work there")
        if words in path.read_text(encoding="utf-8")
    ]
    assert written == []

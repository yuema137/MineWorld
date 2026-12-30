"""`[controller] open_choice`: the rules say what exists and leave the choice to the person, `go` stands among the acts, and
the list of places to walk to leaves out the place one stands in (#945). Off, the request is what it was (the recorded fixtures pin that).

The observations are literals in the wire's shape, and every expected line is written out."""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId
from scripted_seat import (
    OBSERVER,
    PLACE,
    FakeClock,
    Link,
    ScriptedServer,
    perceived,
    spoke,
    until,
    welcome,
)
from support import run
from test_lockstep_seat import hello, serve
from test_speaking_hold import (  # pyright: ignore[reportPrivateUsage]
    SAY_TO_BOB,
    _Answers,  # pyright: ignore[reportPrivateUsage]
    _bob,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
    _submits,  # pyright: ignore[reportPrivateUsage]
    _talk_to_bob,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.config import CognitionConfig, ControllerConfig, controller_for
from mineworld_cognition.controller.log import read_decisions, replay_log
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.inspect.claims.shown import Sources
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.record import RecordingBackend

FLATS, PARK = EntityId("5000000009"), EntityId("5000000003")
OLD = 'Use "say" only to speak to someone listed under "I can talk to"; when it says nobody, choose "nothing". '
NEW = (
    'Use "say" only to speak to someone listed under "I can talk to"; when it says nobody, there is nobody you can'
    " speak to. "
)
LEANS = (
    "When someone has just spoken to you, you may answer them or do nothing. Conversations end; you need not reply to"
    " every line."
)
OPEN = "When someone has just spoken to you, the acts listed are open to you."
TAKE_UP = (
    "When you answer someone, answer as yourself, using what you remember of them, and quote the memories you used.\n"
    "If WHAT I REMEMBER begins with what you and that person said to each other before, your answer must take it up: in"
    " your words, mention what they told you there, and quote those lines in recalls.\n"
)
FORM = (
    "Choose only among the people and offers listed. Never invent people, events or numbers.\n"
    'When you say what someone told you, quote the lines under "What <that person> and I said to each other before" that'
    " hold those facts, not the words they just said to you.\n"
    'Lines where "I said" something, or did something, are your own: they are there to remind you, never quote them in'
    " recalls."
)
"""What stays of the rules under the example: how a memory is quoted."""
NOTHING = '{"act": "nothing", "to": null, "words": "", "offer": null, "recalls": []}'


def _at(place: str) -> dict[str, Any]:
    return {"place": {"entity": place, "entity_type": "place"}, "local": None, "facing": None}


def _named(entity: str, kind: str, name: str, **mine: object) -> dict[str, Any]:
    records = {"display-name": {"name": name}, **mine}
    return {
        "id": entity,
        "entity_type": kind,
        "location": None,
        "tags": [],
        "components": [
            {"entity": entity, "component_type": slug, "schema_version": 1, "payload": payload}
            for slug, payload in records.items()
        ],
    }


def _observation(here: str, at: int = 22 * 3600, *, ways: tuple[str, ...] = ()) -> dict[str, Any]:
    """My home is the flats, and my next part of the day is there too."""
    flats = {"entity": FLATS, "entity_type": "place"}
    later = {"place": flats, "label": "home", "from": at + 3600, "punctual": False}
    agenda = {"place": flats, "label": "home", "since": 0, "until": at + 3600, "next": later}
    walks = [
        {"place": {"entity": way, "entity_type": "place"}, "doors": 1, "length": 1_340}
        for way in ways
    ]
    me = _named(OBSERVER, "person", "Alice", ways=walks, home={"place": flats}, agenda=agenda)
    return {
        "observer": OBSERVER,
        "at": at,
        "self_location": _at(here),
        "entities": [
            me,
            _named(FLATS, "place", "The Flats"),
            _named(PLACE, "place", "The Daily Bean"),
            _named(PARK, "place", "Pocket Park"),
        ],
        "relations": [],
        "events": [],
        "affordances": [],
    }


def _texts(raw: dict[str, Any], *, on: bool) -> tuple[str, str]:
    situation = Situation.of(
        Observation.model_validate(raw), NameBook.load(open_view()), elsewhere_only=on
    )
    trigger = Trigger(event=EventId("9"), kind="upcoming", speaker=None, words="")
    memory = MemorySection(lines=())
    request = build_request(
        EntityKey("alice"), Persona(), situation, memory, trigger, (), open_choice=on
    )
    return request.messages[0].text, request.messages[1].text


def test_the_switch_is_off_unless_asked_for_and_one_seat_can_have_it_alone() -> None:
    assert ControllerConfig().open_choice is False
    config = CognitionConfig.model_validate(
        {
            "recording": {"mode": "scripted"},
            "seat_overrides": {"alice": {"controller": {"open_choice": True}}},
        }
    )
    assert controller_for(config, "alice").open_choice is True
    assert controller_for(config, "bob").open_choice is False


def test_away_from_home_only_the_sentences_that_tell_me_what_to_choose_change() -> None:
    raw = _observation(PLACE, ways=(PARK, FLATS))
    (rules, told), (open_rules, open_told) = _texts(raw, on=False), _texts(raw, on=True)
    changes = (
        ("(say, attempt or nothing)", "(say, attempt, go or nothing)"),
        (OLD, NEW),
        (LEANS, OPEN),
        (TAKE_UP, ""),
    )
    expected = rules
    for old, new in changes:
        assert expected.count(old) == 1, old
        expected = expected.replace(old, new)
    assert open_rules == expected
    assert open_rules.endswith(FORM)
    assert open_told == told
    assert "Places I can walk to: Pocket Park, The Flats (my home)\n" in told


def test_at_home_my_home_is_not_a_place_to_walk_to_and_my_day_still_names_it() -> None:
    raw = _observation(FLATS, ways=(PLACE, PARK))
    told, open_told = _texts(raw, on=False)[1], _texts(raw, on=True)[1]
    assert "Places I can walk to: The Daily Bean, Pocket Park, The Flats (my home)\n" in told
    # The defect's name goes, and nothing else does.
    assert open_told == told.replace("Pocket Park, The Flats (my home)\n", "Pocket Park\n")
    assert "My day now: home at The Flats (my home) until 23:00. I am there.\n" in open_told
    assert "Next: home at The Flats (my home) from 23:00.\n" in open_told


def test_with_nowhere_else_to_walk_i_still_read_my_day_and_no_way_to_go() -> None:
    raw = _observation(FLATS)
    for record in raw["entities"][0]["components"]:
        if record["component_type"] == "agenda":
            del record["payload"]["next"]
    rules, told = _texts(raw, on=True)
    assert "MY DAY\nNow: 22:00\nMy home: The Flats (my home).\n" in told
    assert "Places I can walk to" not in told and '"go"' not in rules
    assert "(say, attempt or nothing)" in rules, "no place, no `go` among the acts"


@pytest.mark.parametrize("reasons", [False, True])
@pytest.mark.parametrize("parts", [False, True])
def test_a_seat_takes_the_switch_and_its_log_replays(
    tmp_path: Path, parts: bool, reasons: bool
) -> None:
    """The lockstep seat at home, spoken to: its request has the switch's form, and the logged decision replays to the
    same request. An answer that may hold words and an act has its own rules, which never told anybody to choose nothing;
    there the rest of the switch holds alike, and so it does beside `keep_reasons`."""
    answer = (
        '{"talk": "none", "to": null, "words": "", "act": "nothing", "offer": null, "recalls": []}'
    )
    asked: dict[bool, str] = {}
    for on in (False, True):
        home, cassette = tmp_path / str(on), tmp_path / f"{on}.jsonl"
        home.mkdir()
        step = {
            "t": "step",
            "seat": "alice",
            "at": 22 * 3600,
            "observation": _observation(FLATS, ways=(PLACE,)),
            "perceived": [spoke("2", speaker="5", at=22 * 3600)],
            "through": "2",
        }
        backend = _Answers(answer if parts else NOTHING)
        status, _ = serve(
            home,
            [hello(), step, {"t": "bye"}],
            RecordingBackend(backend, cassette, binding="local", model="fake-model"),
            controller={"open_choice": on, "words_with_act": parts, "keep_reasons": reasons},
        )
        assert status == 0
        log = home / "store" / "alice.decisions.jsonl"
        (record,) = read_decisions(log)
        assert ("open_choice" in log.read_text(encoding="utf-8")) is on
        assert record.input.open_choice is on
        assert (NEW in Sources(record).everything()) is on, (
            "what the `claims` report reads as shown"
        )
        report = run(replay_log(log, cassette))
        assert report.checked == 1 and report.mismatches == (), report
        (request,) = backend.requests
        asked[on] = "\n".join(message.text for message in request.messages)
    home_listed = "Places I can walk to: The Daily Bean, The Flats (my home)\n"
    assert home_listed in asked[False] and home_listed not in asked[True]
    assert (NEW in asked[True], OLD in asked[False]) == (not parts, not parts)
    assert OLD not in asked[True]
    for told_what_to_do in (LEANS, TAKE_UP):
        assert told_what_to_do in asked[False] and told_what_to_do not in asked[True]
    assert OPEN in asked[True] and FORM in asked[True]
    assert ['"why"' in asked[on] for on in (False, True)] == [reasons, reasons]


def test_a_lockstep_seat_asked_again_after_a_refusal_still_has_the_shorter_list(
    tmp_path: Path,
) -> None:
    raw = _with_bob(_observation(FLATS, at=4, ways=(PLACE,)))
    step = {"t": "step", "seat": "alice", "at": 4, "observation": raw}
    step |= {"perceived": [spoke("2", speaker="5", at=4)], "through": "2"}
    backend = _Answers(SAY_TO_BOB)
    serve(tmp_path, [hello(), step, {"t": "bye"}], backend, controller={"open_choice": True})
    assert len(backend.requests) == 2, "the world refused the first"
    for request in backend.requests:
        assert "Places I can walk to: The Daily Bean\n" in request.messages[1].text


def _with_bob(raw: dict[str, Any]) -> dict[str, Any]:
    raw["entities"].append(_bob(None) | {"location": _at(raw["self_location"]["place"]["entity"])})
    raw["affordances"] = [_talk_to_bob(True)]
    return raw


def test_a_hosted_seat_asked_again_after_a_refusal_still_has_the_shorter_list(
    tmp_path: Path,
) -> None:
    """The second request is built from the newest observation, not from the consult's first."""
    raw = _with_bob(_observation(FLATS, at=4, ways=(PLACE,)))
    frame = {"t": "observation", "seq": 1, "revision": 1, "acted_through": None, "observation": raw}
    link, backend = Link(welcome(resume=1), json.dumps(frame)), _Answers(SAY_TO_BOB)

    async def scenario() -> None:
        runner = _runner(tmp_path, ScriptedServer(link), backend, FakeClock(), open_choice=True)
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", spoke("2", speaker="5", at=4)))
        await until(lambda: bool(_submits(link)), "the reply")
        token = _submits(link)[0]["token"]
        refused = {"rejected": "unavailable"}
        link.say(json.dumps({"t": "result", "token": token, "action_id": "7", "result": refused}))
        await until(lambda: len(backend.requests) == 2, "the second request")
        task.cancel()
        await asyncio.gather(task, return_exceptions=True)

    run(scenario())
    for request in backend.requests:
        assert "Places I can walk to: The Daily Bean\n" in request.messages[1].text

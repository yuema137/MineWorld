"""FR-1 B5 and the CC-d merge: what a seat's own step or frame teaches is known before its facts become memory lines.

A remembered line is stored as text, so the names and units it is written in are those known when it is absorbed. The
red team found genesis remembered as "hired to work at somewhere" and "costs an amount" (`_reviews/861-20261222.md`).

```text
lockstep   the first step's observation is learned from before the step's facts are absorbed
hosted     a worded fact, live or missed, that arrives before the first observation waits for it, also after
           a handback; an unworded backfill does not
refusals   a worded refusal reaches the re-ask on both paths; so does the wire code of an unworded one, also after a
           hold (CC-d); an offer refused `busy` for a line in flight is still talkable after it when it is worded
```

Wordings are the texts `systems/employment/src/{terms,wording}.rs` and `systems/notices/src/wording.rs` write.
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import seat_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId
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
from support import completion, run
from test_controller_seat import REFUSING, ScriptedAnswers
from test_controller_seat import (
    _runner as _seat_runner,  # pyright: ignore[reportPrivateUsage]
)
from test_lockstep_seat import (
    NOTHING,
    FakeRun,
    _no_wait,  # pyright: ignore[reportPrivateUsage]
    config,
    hello,
    observation,
    serve,
    step,
)
from test_speaking_hold import (
    ALICE,
    BOB,
    LINE_ENDS,
    SAY_TO_BOB,
    _Answers,  # pyright: ignore[reportPrivateUsage]
    _frame,  # pyright: ignore[reportPrivateUsage]
    _line,  # pyright: ignore[reportPrivateUsage]
    _observation,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _submits,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.config import build_router
from mineworld_cognition.controller import lockstep_host
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.situation import Situation, learn_from
from mineworld_cognition.gateway import Lockstep
from mineworld_cognition.memory.names import NameBook

STAFF_RULE = (
    'Posted on staff.rules: My employer\'s rule: while "Fines for lateness" is in force, a shift started more than '
    "5 minutes late costs $0.05 for each started minute after that, or for every minute of a missed shift, at most "
    "$3.00 a shift."
)
WORDED_REFUSAL = {
    "text": "I cannot talk to {0} now",
    "refs": [{"entity": {"id": BOB, "as": "person"}}],
}


def _fact(event: str, event_type: str, at: int, wording: dict[str, Any]) -> dict[str, Any]:
    fact = spoke(event, speaker="48", at=at)
    fact["event_type"] = event_type
    fact["subjects"], fact["participants"], fact["place"] = [OBSERVER], [OBSERVER], None
    fact["payload"] = {"event_type": event_type, "schema_version": 1, "payload": {}}
    fact["wording"] = wording
    return fact


def _hired(event: str, at: int) -> dict[str, Any]:
    place = {"entity": {"id": PLACE, "as": "place"}}
    return _fact(event, "hired", at, {"text": "I was hired to work at {0}.", "refs": [place]})


def _standing_notice(event: str, at: int) -> dict[str, Any]:
    return _fact(
        event,
        "notice-published",
        at,
        {
            "text": 'Posted on staff.rules: My employer\'s rule: while "Fines for lateness" is in force, a shift '
            "started more than {2} late costs {0} for each started minute after that, or for every minute of a missed "
            "shift, at most {1} a shift.",
            "refs": [
                {"amount": {"value": 5, "unit": "money"}},
                {"amount": {"value": 300, "unit": "money"}},
                {"duration": 300},
            ],
        },
    )


def _disclosing(at: int) -> dict[str, Any]:
    """My place, named, and economy's `units` record on me: all a first observation says of names and money."""
    shown = observation(at)

    def disclosed(entity: str, kind: str, component: str, payload: object) -> dict[str, Any]:
        return {
            "id": entity,
            "entity_type": kind,
            "location": None,
            "tags": [],
            "components": [
                {
                    "component_type": component,
                    "schema_version": 1,
                    "entity": entity,
                    "payload": payload,
                }
            ],
        }

    money = {"units": [{"unit": "money", "symbol": "$", "scale": 2}]}
    shown["entities"] = [
        disclosed(OBSERVER, "person", "units", money),
        disclosed(PLACE, "place", "display-name", {"name": "Station Hall"}),
    ]
    return shown


def _remembered(prompt: str) -> str:
    return prompt.split("WHAT I REMEMBER", 1)[1]


def _first_step(tmp_path: Path, *facts: dict[str, Any]) -> str:
    """What the consult on Bob's line in the world's first step remembers of `facts`, which that step carries."""
    first = step(100, *facts, spoke("9", speaker=BOB, at=100))
    first["observation"] = _disclosing(100)
    backend = _Answers(NOTHING)
    status, _ = serve(tmp_path, [hello(), first, {"t": "bye"}], backend)
    assert status == 0
    (asked,) = backend.requests
    return _remembered(asked.messages[1].text)


def test_what_a_shop_calls_a_thing_is_still_known_after_its_catalogue_is_out_of_sight() -> None:
    bread = EntityId("4000000040")
    in_shop = _disclosing(4)
    kinds = [{"item": {"entity": bread, "entity_type": "item"}, "name": "Bread"}]
    in_shop["entities"][1]["components"].append(
        {
            "component_type": "item-catalogue",
            "schema_version": 1,
            "entity": PLACE,
            "payload": {"kinds": kinds},
        }
    )
    with seat_view() as store:
        learn_from(Observation.model_validate(in_shop), NameBook.load(store))
        later = NameBook.load(store)
        learn_from(Observation.model_validate(_disclosing(60)), later)
        assert later.kind(bread) == "Bread"


def test_a_rule_in_force_at_genesis_is_remembered_with_its_amounts_on_the_first_step(
    tmp_path: Path,
) -> None:
    # Mutant: absorbing before `learn_from` remembers "costs an amount for each started minute, at most an amount".
    remembered = _first_step(tmp_path, _standing_notice("2", 100))
    assert STAFF_RULE in remembered, remembered
    assert "an amount" not in remembered


def test_a_job_held_at_genesis_is_remembered_with_its_place_on_the_first_step(
    tmp_path: Path,
) -> None:
    remembered = _first_step(tmp_path, _hired("2", 100))
    assert "I was hired to work at Station Hall." in remembered, remembered
    assert "somewhere" not in remembered


def test_a_hosted_worded_fact_before_the_first_observation_waits_for_its_names_and_units(
    tmp_path: Path,
) -> None:
    # The server sends live facts of a revision before the observation of it (PROTOCOL.md §5.8 "Order").
    backend = _Answers(NOTHING)

    async def scenario() -> None:
        link = Link(_welcome_at_scale(1))
        task = asyncio.create_task(
            _runner(tmp_path, ScriptedServer(link), backend, FakeClock()).run()
        )
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("3", _hired("2", 4), _standing_notice("3", 4)))
        await _settle()
        shown = {"t": "observation", "seq": 1, "revision": 1, "acted_through": None}
        link.say(json.dumps({**shown, "observation": _disclosing(4)}))
        link.say(perceived("9", spoke("9", speaker=BOB, at=4)))
        await until(lambda: len(backend.requests) == 1, "the consult on Bob's line")
        await _stop(task)

    run(scenario())
    remembered = _remembered(backend.requests[0].messages[1].text)
    assert STAFF_RULE in remembered, remembered
    assert "I was hired to work at Station Hall." in remembered, remembered


def test_after_a_handback_a_worded_fact_waits_for_the_new_seats_first_observation(
    tmp_path: Path,
) -> None:
    # #879 forgets the old seat's frame at the rejoin, so B5's wait applies again: this fact comes before frame 1 of the
    # new connection, and what the first seat saw disclosed neither the place's name nor the unit.
    refusals = iter([True])
    asked: list[CompletionRequest] = []

    def answer(request: CompletionRequest) -> Completion | BackendFailure:
        asked.append(request)
        return REFUSING if next(refusals, False) else completion(NOTHING)

    async def scenario() -> None:
        first = Link(welcome(resume=1, took_over="hosted"), _frame(500, 4, speaking_until=None))
        second = Link(welcome(resume=2, took_over="hosted"))
        task = asyncio.create_task(
            _seat_runner(
                tmp_path,
                ScriptedServer(first, second),
                FakeClock(),
                ScriptedAnswers(answer),
                daily_life=False,
            ).run()
        )
        await until(lambda: "join" in first.kinds(), "the first join")
        first.say(perceived("2", _line("2", at=4, ends=None)))
        await until(lambda: len(second.joins()) == 1, "the rejoin after the handback")
        second.say(perceived("4", _hired("3", 60), _standing_notice("4", 60)))
        await _settle()
        shown = {"t": "observation", "seq": 1, "revision": 1, "acted_through": None}
        second.say(json.dumps({**shown, "observation": _disclosing(60)}))
        second.say(perceived("9", spoke("9", speaker=BOB, at=60)))
        await until(lambda: len(asked) == 2, "the consult on Bob's line after the rejoin")
        await _stop(task)

    run(scenario())
    remembered = _remembered(asked[1].messages[1].text)
    assert STAFF_RULE in remembered, remembered
    assert "I was hired to work at Station Hall." in remembered, remembered


class _Refusing(FakeRun):
    """A run whose world refuses every request with `code`, worded or not."""

    def __init__(self, frames: list[dict[str, Any]], wording: dict[str, Any] | None) -> None:
        super().__init__(frames)
        self._refusal = _refused(wording)

    def write(self, line: str) -> None:
        super().write(line)
        if json.loads(line)["t"] == "submit":
            answer = json.loads(self._to_send[0])
            answer["result"] = {"t": "result", "action_id": "9", **self._refusal}
            self._to_send[0] = json.dumps(answer)


def _refused(wording: dict[str, Any] | None) -> dict[str, Any]:
    system = {"code": "not-now", "detail": "a developer note"}
    refusal: dict[str, Any] = {"result": {"rejected": {"system": system}}}
    return refusal if wording is None else {**refusal, "wording": wording}


REFUSALS = pytest.mark.parametrize(
    ("wording", "relayed"),
    [(WORDED_REFUSAL, "I cannot talk to Bob now"), (None, "not-now")],
    ids=["worded", "code"],
)


def _relayed(backend: _Answers, relayed: str) -> None:
    asked_again = "\n".join(message.text for message in backend.requests[1].messages)
    assert relayed in asked_again, asked_again
    assert "a developer note" not in asked_again


@REFUSALS
def test_a_lockstep_refusal_reaches_the_reask_in_the_packs_words_or_its_code(
    tmp_path: Path, wording: dict[str, Any] | None, relayed: str
) -> None:
    # The merge of #862 (CC-d) rewrote the `Answered(...)` this passes through; without its `wording=` the worded case
    # relays "not-now".
    spoken = step(30, _line("2", at=30, ends=None))
    spoken["observation"] = _observation(30, speaking_until=None)
    chosen = config(tmp_path)
    backend = _Answers(SAY_TO_BOB)
    router = build_router(chosen, scripted=backend, lockstep=Lockstep(attempts=2, sleep=_no_wait))
    fake = _Refusing([hello(), spoken, {"t": "bye"}], wording)

    async def serving() -> int:
        try:
            return await lockstep_host.serve(
                chosen,
                [LmSeat(key=ALICE, memory=None)],
                router=router,
                store_dir=tmp_path / "store",
                channel=fake,
            )
        finally:
            await router.aclose()

    assert run(serving(), timeout_s=30) == 0
    assert "submit" in fake.kinds()
    _relayed(backend, relayed)


@REFUSALS
def test_a_held_reply_the_world_refuses_at_last_relays_why(
    tmp_path: Path, wording: dict[str, Any] | None, relayed: str
) -> None:
    backend = _Answers(SAY_TO_BOB)

    async def scenario() -> None:
        link = Link(_welcome_at_scale(12), _frame(1, 4, speaking_until=LINE_ENDS))
        task = asyncio.create_task(
            _runner(tmp_path, ScriptedServer(link), backend, FakeClock()).run()
        )
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", _line("2", at=4, ends=LINE_ENDS)))
        await until(lambda: len(backend.requests) == 1, "the consult on Bob's line")
        await _settle()
        assert _submits(link) == [], "held while Bob still speaks"
        link.say(_frame(2, LINE_ENDS, speaking_until=None))
        await until(lambda: len(_submits(link)) == 1, "the held reply")
        (submit,) = _submits(link)
        answer = {"t": "result", "token": submit["token"], "action_id": "7", **_refused(wording)}
        link.say(json.dumps(answer))
        await until(lambda: len(backend.requests) == 2, "the re-ask")
        await _stop(task)

    run(scenario())
    _relayed(backend, relayed)


def test_a_worded_talk_refused_busy_for_a_line_in_flight_is_still_talkable_after_it() -> None:
    shown = _observation(4, speaking_until=LINE_ENDS)
    shown["affordances"][0]["wording"] = {
        "text": "talk to {0}",
        "refs": [{"entity": {"id": BOB, "as": "person"}}],
    }
    with seat_view() as store:
        situation = Situation.of(
            Observation.model_validate(shown), NameBook.load(store), holding=True
        )
    assert situation.talk_after == ("Bob",)

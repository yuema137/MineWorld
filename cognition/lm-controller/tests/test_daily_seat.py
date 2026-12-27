"""The thinking rhythm in the lockstep seat (`pr-lm-daily-life.md` r3, C2: D-LDL-6, D-LDL-7; mutants M8, M9).

A scripted run (`test_lockstep_seat.FakeRun`) plays `mineworld run --cognition`'s side of the pipe, so each step's
observation is a literal and the world's answer to a `walk-to` is chosen by the case:

```text
reached   a `go` the world accepted is followed by one `reached` consult when the walk's record is gone;
          a refused `go` arms nothing
asleep    an arrival detected while my `asleep` record is disclosed is dropped, not greeted, and counted
state     the daily state is written to the seat's state file
```
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.ids import EntityId, EventId
from scripted_seat import OBSERVER, PLACE, spoke
from support import completion
from test_lockstep_seat import NOTHING, hello, serve, step

from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.controller import lockstep
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.triggers import Greetings

PARK = "4"
H = 3600


def _component(kind: str, payload: object) -> dict[str, Any]:
    return {"entity": OBSERVER, "component_type": kind, "schema_version": 1, "payload": payload}


def _offer(action: str) -> dict[str, Any]:
    return {
        "action_type": action,
        "target": None,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
    }


def _day_step(
    at: int, *facts: dict[str, Any], walking: bool = False, asleep: bool = False
) -> dict[str, Any]:
    """Alice at place 3 at `at`; her part of the day, since 14:00, is a walk at the park (place 4)."""
    frame = step(at, *facts)
    mine = [
        _component(
            "agenda",
            {
                "place": {"entity": PARK, "entity_type": "place"},
                "label": "walk",
                "since": 14 * H,
                "until": 18 * H,
            },
        ),
        _component(
            "ways",
            [{"place": {"entity": PARK, "entity_type": "place"}, "doors": 1, "length": 1_340}],
        ),
        _component(
            "display-name",
            {"name": "Alice"},
        ),
    ]
    if walking:
        mine.append(_component("walking", {}))
    if asleep:
        mine.append(_component("asleep", {"asleep": True, "since": at - 600}))
    frame["observation"]["entities"] = [
        {
            "id": OBSERVER,
            "entity_type": "person",
            "location": {
                "place": {"entity": PLACE, "entity_type": "place"},
                "local": None,
                "facing": None,
            },
            "tags": [],
            "components": mine,
        }
    ]
    frame["observation"]["affordances"] = [_offer("walk-to")]
    return frame


def _goes_when_spoken_to(request: CompletionRequest) -> Completion:
    user = request.messages[1].text if len(request.messages) > 1 else ""
    if "said to me:" in user.rsplit("WHAT JUST HAPPENED\n", 1)[-1]:
        choice: dict[str, object] = {
            "act": "go",
            "to": None,
            "words": "",
            "offer": None,
            "recalls": [],
            "place": "somewhere",
            "amount": None,
        }
        return completion(json.dumps(choice))
    return completion(NOTHING)


@pytest.mark.parametrize("accepted", [True, False])
def test_a_go_the_world_accepted_ends_in_one_reached_consult_and_a_refused_one_in_none(
    tmp_path: Path, accepted: bool
) -> None:
    """Then the rhythm: 60 world minutes after the last consult, one `rhythm` consult, whatever came before."""
    frames = [
        hello(),
        _day_step(14 * H, spoke("2", speaker="5", at=14 * H)),
        _day_step(14 * H + 30, walking=accepted),
        _day_step(14 * H + 60),
        _day_step(14 * H + 90),
        _day_step(14 * H + 59 * 60),
        _day_step(14 * H + 61 * 60),
        {"t": "bye"},
    ]
    # The rhythm is off unless a config asks for it (ARC-398).
    backend = ScriptedBackend(_goes_when_spoken_to)
    status, _ = serve(
        tmp_path, frames, backend, accept=accepted, controller={"think_every_minutes": 60}
    )
    assert status == 0
    decisions = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    kinds = [decision.input.trigger.kind for decision in decisions]
    assert kinds == (["spoken_to", "reached", "rhythm"] if accepted else ["spoken_to", "rhythm"])
    if accepted:
        assert decisions[1].input.trigger.words == "I stopped walking at somewhere."
    assert decisions[-1].input.trigger.words == "Time has passed; it is now 15:01."
    state = json.loads((tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8"))
    assert state["daily"] == {
        "last_consult_at": 14 * H + 61 * 60,
        "walk_to": None,
        "part_since": 14 * H,
    }


def _arrival(*_arguments: object, **_named: object) -> list[Trigger]:
    """`detect`, patched: one arrival of person 5, on the fact at 02:00."""
    return [Trigger(event=EventId(str(2 * H)), kind="arrived", speaker=EntityId("5"), words="")]


@pytest.mark.parametrize("asleep", [True, False])
def test_an_arrival_while_i_sleep_is_dropped_and_counted_and_one_while_awake_is_held(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, asleep: bool
) -> None:
    held: list[Trigger] = []
    monkeypatch.setattr(lockstep, "detect", _arrival)
    original = Greetings.arrived

    def arrived(self: Greetings, trigger: Trigger, at: int) -> None:
        held.append(trigger)
        original(self, trigger, at)

    monkeypatch.setattr(Greetings, "arrived", arrived)
    # The fact the patched `detect` reports as an arrival (its id, `heard_at`'s key); a line not to me, so only the
    # arrival can raise a consult.
    fact = spoke(str(2 * H), speaker="5", listener="6", at=2 * H)
    frames = [hello(), _day_step(2 * H, fact, asleep=asleep), {"t": "bye"}]
    status, _ = serve(tmp_path, frames, ScriptedBackend(lambda _: completion(NOTHING)))
    assert status == 0
    lines = (tmp_path / "store" / "alice.decisions.jsonl").read_text(encoding="utf-8").splitlines()
    counters = [json.loads(line) for line in lines if '"kind":"counters"' in line.replace(" ", "")]
    assert counters and counters[-1]["asleep_dropped"] == (1 if asleep else 0)
    assert len(held) == (0 if asleep else 1)


def _arrival_on_its_fact(
    fresh: tuple[Any, ...], *_arguments: object, **_named: object
) -> list[Trigger]:
    """`detect`, patched: person 5's arrival, only in the step that carries its fact (id 7200)."""
    return _arrival() if any(str(fact.id) == str(2 * H) for fact in fresh) else []


def _talk_to_5(frame: dict[str, Any]) -> dict[str, Any]:
    offer = _offer("talk")
    offer["target"] = "5"
    frame["observation"]["affordances"].append(offer)
    return frame


def test_an_arrival_held_while_awake_is_dropped_when_i_fall_asleep(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The arrival waits for reach while I am awake; I fall asleep before Bob is in reach: no greeting consult while
    asleep (the C3 run found three such before this was closed), one counted drop."""
    monkeypatch.setattr(lockstep, "detect", _arrival_on_its_fact)
    fact = spoke(str(2 * H), speaker="5", listener="6", at=2 * H)
    frames = [
        hello(),
        _day_step(2 * H, fact),
        _talk_to_5(_day_step(2 * H + 30, asleep=True)),
        {"t": "bye"},
    ]
    status, _ = serve(tmp_path, frames, ScriptedBackend(lambda _: completion(NOTHING)))
    assert status == 0
    path = tmp_path / "store" / "alice.decisions.jsonl"
    assert [d.input.trigger.kind for d in read_decisions(path)] == []
    lines = path.read_text(encoding="utf-8").splitlines()
    counters = [json.loads(line) for line in lines if '"kind":"counters"' in line.replace(" ", "")]
    assert counters[-1]["asleep_dropped"] == 1

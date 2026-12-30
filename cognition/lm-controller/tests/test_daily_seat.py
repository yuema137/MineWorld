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
from scripted_seat import OBSERVER, PLACE, spoke
from support import completion
from test_lockstep_seat import NOTHING, hello, serve, step

from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.controller.log import read_decisions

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

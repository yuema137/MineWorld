"""The shared vectors (`cognition/scheduled/tests/vectors.json`, `pr-scheduled-acts.md` §4.3) against the LM seat's
band (`controller.scheduled`): the same cases the Rust band runs (`cognition/scheduled/tests/band.rs`), and the
hosted seat's own — a delayed observation (R2), an unanswered submit (N3), a lost answer and nothing sent (N3).

Each case's acts are read through `ScheduledAct` exactly as `decisions --json` carries them; each observation is
built in the server's wire form; a fired act waits for its answer, as on a hosted seat (`SeatBand`). The wall
clock is the case's own (`wait`), never real time.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any, cast

import pytest
from mineworld_sdk.wire.contract import Observation

from mineworld_cognition.controller import scheduled
from mineworld_cognition.controller.scheduled import ScheduledAct, SeatBand

VECTORS = Path(__file__).resolve().parents[2] / "scheduled" / "tests" / "vectors.json"


def _vectors() -> dict[str, Any]:
    return cast(dict[str, Any], json.loads(VECTORS.read_text(encoding="utf-8")))


def _cases() -> list[dict[str, Any]]:
    return [case for case in _vectors()["cases"] if "python" in case["hosts"]]


def _act(written: dict[str, Any]) -> ScheduledAct:
    source = {"file": "decisions.yaml", "line": 1, "column": 1}
    return ScheduledAct.model_validate({**written, "source": source})


def _observation(vectors: dict[str, Any], observe: dict[str, Any]) -> Observation:
    seat, other = vectors["seat"], vectors["other"]
    components: list[dict[str, Any]] = []
    if observe["board"] is not None:
        notices = [
            {
                "id": number + 1,
                "topic": notice["topic"],
                "publisher": {
                    "entity": seat if notice["by"] == "self" else other,
                    "entity_type": "person",
                },
                "body": {"text": notice["text"]},
                "issued_at": notice["issued_at"],
                "valid_until": notice["issued_at"] + 240 * 60,
            }
            for number, notice in enumerate(observe["board"])
        ]
        components.append(
            {
                "entity": seat,
                "component_type": "notice-board",
                "schema_version": 1,
                "payload": {"notices": notices},
            }
        )
    reason = None if observe["offered"] else {"system": {"code": "asleep", "detail": None}}
    affordance = {
        "action_type": "publish-notice",
        "target": None,
        "available": observe["offered"],
        "unavailable_reason": reason,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
    }
    return Observation.model_validate(
        {
            "observer": seat,
            "at": observe["t"],
            "self_location": None,
            "entities": [
                {
                    "id": seat,
                    "entity_type": "person",
                    "location": None,
                    "tags": [],
                    "components": components,
                }
            ],
            "relations": [],
            "events": [],
            "affordances": [affordance],
        }
    )


@pytest.mark.parametrize("case", _cases(), ids=lambda case: str(case["name"]))
def test_the_shared_vectors_hold_for_the_lm_band(case: dict[str, Any]) -> None:
    vectors = _vectors()
    band = SeatBand(acts=tuple(_act(act) for act in case["acts"]), submitted=set(case["submitted"]))
    wall = 1_000.0
    fired: tuple[int, int] | None = None
    """The act last fired, and the connection it was sent on."""
    for number, event in enumerate(case["events"]):
        if "wait" in event:
            wall += float(event["wait"])
        elif "answer" in event:
            assert fired is not None, f"{case['name']}: event {number} answers nothing"
            band.answered(fired[0], considered=True)
        elif "lost" in event:
            assert fired is not None, f"{case['name']}: event {number} loses nothing"
            band.lost(fired[0], fired[1])
        else:
            observe = event["observe"]
            connection = int(observe.get("connection", 1))
            got = band.next(_observation(vectors, observe), connection, wall)
            expected = event["expect"]
            assert (None if got is None else got[0]) == expected, f"{case['name']}: event {number}"
            if got is not None:
                index, request = got
                act = band.acts[index]
                assert request.action_type == "publish-notice"
                assert request.payload.payload == {
                    "topic": act.fields.topic,
                    "body": {"text": act.fields.text},
                    "valid_for": act.fields.valid_for_minutes * 60,
                }
                fired = (index, connection)


def test_every_shared_case_for_python_ran() -> None:
    names = [case["name"] for case in _cases()]
    assert len(names) == 20, names


def test_an_earliest_act_not_offered_leaves_the_seat_to_its_model(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """§4.2 step 4 (red team 807 N3): when the earliest due act is not offered, the band fires nothing, even though a
    later due act is offered (an act kind whose offer is per act, as `send-message`'s will be)."""
    case = next(case for case in _cases() if case["name"].startswith("two acts due"))
    acts = tuple(_act(act) for act in case["acts"])
    observe = {"t": 114_600, "offered": True, "board": None}
    observation = _observation(_vectors(), observe)

    def only_bus(act: ScheduledAct, seen: Observation) -> bool:
        del seen
        return act.fields.topic == "bus"  # the earliest act, on rail, is not offered

    def every(act: ScheduledAct, seen: Observation) -> bool:
        del act, seen
        return True

    monkeypatch.setattr(scheduled, "offered", only_bus)
    assert scheduled.due(acts, observation, ()) is None
    monkeypatch.setattr(scheduled, "offered", every)
    assert scheduled.due(acts, observation, ()) == 1, "the earliest, rail, once offered"
    monkeypatch.setattr(scheduled, "offered", only_bus)
    assert scheduled.due(acts, observation, (1,)) == 0, (
        "a skipped earliest act lets the next be tried"
    )

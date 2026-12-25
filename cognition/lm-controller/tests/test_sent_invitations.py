"""An LM seat sees the invitations it made: to whom, what, until when, and a decline (operator, 2026-12-22;
`ARC-398`, F-MT2-9). A world that never invites prompts exactly as before."""

from __future__ import annotations

from typing import Any

from memory_fixtures import ALICE, open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityKey, EventId

from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

BO, CY = "7001", "7002"


def _person(entity: str, name: str) -> dict[str, Any]:
    return {
        "id": entity,
        "entity_type": "person",
        "location": None,
        "tags": [],
        "components": [_record(entity, "display-name", {"name": name})],
    }


def _record(entity: str, component: str, payload: object) -> dict[str, Any]:
    return {"entity": entity, "component_type": component, "schema_version": 1, "payload": payload}


def _sent(to: str, kind: str, declined: bool) -> dict[str, Any]:
    person = {"entity": to, "entity_type": "person"}
    return {"to": person, "kind": kind, "at": 28_800, "until": 30_600, "declined": declined}


def _prompt(sent: list[dict[str, Any]] | None) -> tuple[Situation, str]:
    me = _person(ALICE, "Alice")
    if sent is not None:
        me["components"].append(_record(ALICE, "sent-invitations", {"sent": sent}))
    observation = Observation.model_validate(
        {
            "observer": ALICE,
            "at": 28_900,
            "self_location": None,
            "entities": [me, _person(BO, "Bo"), _person(CY, "Cy")],
            "relations": [],
            "events": [],
            "affordances": [],
        }
    )
    situation = Situation.of(observation, NameBook.load(open_view()))
    request = build_request(
        EntityKey("alice"),
        Persona(),
        situation,
        MemorySection(lines=()),
        Trigger(event=EventId("9"), kind="upcoming", speaker=None, words=""),
        (),
    )
    return situation, request.messages[1].text


def test_the_prompt_says_whom_i_invited_and_who_declined() -> None:
    _, user = _prompt([_sent(BO, "coffee", False), _sent(CY, "chess", True)])
    assert "I invited Bo (coffee): no answer yet, open until 08:30\n" in user
    assert "I invited Cy (chess): they declined\n" in user


def test_without_the_record_nothing_is_added() -> None:
    situation, user = _prompt(None)
    assert "I invited" not in user
    assert "invited" not in situation.model_dump(mode="json")

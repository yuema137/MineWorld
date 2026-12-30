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


def _prompt(
    sent: list[dict[str, Any]] | None,
    records: tuple[tuple[str, object], ...] = (),
    about: str = ALICE,
) -> tuple[Situation, str]:
    me = _person(ALICE, "Alice")
    people = {ALICE: me, BO: _person(BO, "Bo"), CY: _person(CY, "Cy")}
    people[about]["components"] += [_record(about, kind, payload) for kind, payload in records]
    if sent is not None:
        me["components"].append(_record(ALICE, "sent-invitations", {"sent": sent}))
    observation = Observation.model_validate(
        {
            "observer": ALICE,
            "at": 28_900,
            "self_location": None,
            "entities": list(people.values()),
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


def _worded(text: str, *refs: object) -> dict[str, Any]:
    return {"wording": {"text": text, "refs": list(refs)}}


def test_a_record_about_me_whose_entries_are_worded_is_shown_in_its_owners_words() -> None:
    """LT-s r4 §10a.2: one line for each entry, of a pack nobody here has heard of; with the day of an instant."""
    bo = {"entity": {"id": BO, "as": "person"}}
    moored = {
        "berths": [
            _worded("{0} lets me moor at the third pile, until {1}.", bo, {"instant": 2 * 86_400}),
            _worded("The fee is paid."),
            {"wording": "not a wording"},
            {"until": 5},
        ],
        "count": 2,
    }
    situation, user = _prompt(None, (("moorings", moored),))
    said = ("Bo lets me moor at the third pile, until Day 3 00:00.", "The fee is paid.")
    assert situation.standing == said
    assert f"{said[0]}\n{said[1]}\n" in user


def test_a_worded_record_about_somebody_else_is_never_read_as_mine() -> None:
    moored = {"berths": [_worded("The fee is paid.")]}
    _, before = _prompt(None)
    situation, user = _prompt(None, (("moorings", moored),), about=BO)
    assert situation.standing == () and user == before


def test_recollections_rows_are_left_to_their_own_section_and_nothing_else_changes() -> None:
    rows = {"rows": [_worded("I ate a pear.")]}
    plain, before = _prompt(None)
    situation, user = _prompt(None, (("recollection", rows), ("tide", {"levels": [{"high": 3}]})))
    assert situation.standing == () and user == before
    assert "standing" not in plain.model_dump(mode="json")

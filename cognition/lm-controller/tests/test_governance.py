"""An LM seat sees the provisions and its open ballots, tells the two votes apart, and votes from a
recorded answer with no live model (ARC-380; `pr-gov-a-provisions.md` §3.4, C5). Nothing votes for it."""

from __future__ import annotations

from typing import Any

from memory_fixtures import ALICE, open_view
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityKey, EventId

from mineworld_cognition.backend.model import Completion, Usage
from mineworld_cognition.controller.choice import ContentFailure, parse_choice
from mineworld_cognition.controller.intent import build
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.controller.triggers import feeling_due, felt_of
from mineworld_cognition.controller.validate import Attempt, validate
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

AT = 18 * 3600 + 60


def _record(component: str, payload: object) -> dict[str, Any]:
    return {"entity": ALICE, "component_type": component, "schema_version": 1, "payload": payload}


def _vote(choice: str) -> dict[str, Any]:
    return {
        "action_type": "vote",
        "target": None,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
        "payload": {"ballot": 1, "choice": choice},
        # The wording governance gives the offer since FR-1 (`systems/governance/src/wording.rs`).
        "wording": {
            "text": f'vote {choice} on ballot 1: enact the provision "Fines for lateness"',
            "refs": [],
        },
    }


def _observation(governed: bool, effects: list[dict[str, Any]] | None = None) -> Observation:
    records = [_record("display-name", {"name": "Alice"})]
    if governed:
        records += [
            _record(
                "provisions",
                [{"provision": "lateness-fines", "title": "Fines for lateness", "in_force": False}],
            ),
            _record(
                "ballots",
                [
                    {
                        "ballot": 1,
                        "provision": "lateness-fines",
                        "change": "enact",
                        "closes_at": 33 * 3600,
                        "voted": False,
                    }
                    | ({} if effects is None else {"effects": effects})
                ],
            ),
        ]
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": AT,
            "self_location": None,
            "entities": [
                {
                    "id": ALICE,
                    "entity_type": "person",
                    "location": None,
                    "tags": [],
                    "components": records,
                }
            ],
            "relations": [],
            "events": [],
            "affordances": [_vote("yes"), _vote("no")] if governed else [],
        }
    )


def _user(situation: Situation) -> str:
    request = build_request(
        EntityKey("alice"),
        Persona(),
        situation,
        MemorySection(lines=()),
        Trigger(event=EventId("9"), kind="upcoming", speaker=None, words=""),
        (),
    )
    return request.messages[1].text


def test_the_prompt_states_the_ballot_and_two_distinct_worded_votes_and_no_provision_label() -> (
    None
):
    observation = _observation(governed=True)
    situation = Situation.of(observation, NameBook.load(open_view()))
    assert [offer.detail for offer in situation.offers] == [None, None]
    user = _user(situation)
    # A-3 (FR-1 §6.3): no static `Provision … in force` line, whatever the record says.
    assert "Provision " not in user and "in force" not in user.replace('"Fines for lateness"', "")
    assert "Ballot 1 open until 09:00: enact lateness-fines; I have not voted" in user
    assert '1. vote yes on ballot 1: enact the provision "Fines for lateness"' in user
    assert '2. vote no on ballot 1: enact the provision "Fines for lateness"' in user


def test_a_world_without_governance_renders_as_before() -> None:
    situation = Situation.of(_observation(governed=False), NameBook.load(open_view()))
    assert situation.governance == ()
    dumped = situation.model_dump(mode="json")
    assert "governance" not in dumped, "left out of the log, so an older log reads the same"


def test_a_recorded_answer_votes_through_the_offer_it_names() -> None:
    observation = _observation(governed=True)
    situation = Situation.of(observation, NameBook.load(open_view()))
    # The recorded model answer (no live model): attempt offer 2, the `no` vote.
    recorded = Completion(
        text='{"act": "attempt", "to": null, "words": "", "offer": 2, "recalls": [], "place": null,'
        ' "amount": null}',
        finish="complete",
        usage=Usage(input_tokens=1, output_tokens=1, estimated=True),
    )
    choice = parse_choice(recorded)
    assert not isinstance(choice, ContentFailure)
    proposal = validate(choice, situation, MemorySection(lines=()))
    assert isinstance(proposal, Attempt)
    request = build(proposal, observation)
    assert request is not None and not hasattr(request, "reason")
    dumped = request.model_dump(mode="json")
    assert dumped["payload"]["action_type"] == "vote"
    assert dumped["payload"]["payload"] == {"ballot": 1, "choice": "no"}


def test_what_the_ballot_would_change_follows_its_own_line_in_my_names() -> None:
    fine = "a shift started late or missed costs {0} for each started minute, at most {1} a shift."
    money = [{"amount": {"value": value, "unit": "money"}} for value in (5, 300)]
    effects: list[dict[str, Any]] = [
        {
            "text": f"If it passes, for 2 employees at {{2}}: {fine}",
            "refs": [*money, {"entity": {"id": "77", "as": "place"}}],
        },
        {"text": "Now, for the same 2 employees: nothing is deducted for lateness.", "refs": []},
    ]
    names = NameBook.load(open_view())
    names.learn_unit("money", "$", 2)
    situation = Situation.of(_observation(governed=True, effects=effects), names)
    # A voter who never learned the café's name reads "somewhere", as in every wording.
    assert situation.governance == (
        "Ballot 1 open until 09:00: enact lateness-fines; I have not voted",
        "If it passes, for 2 employees at somewhere: a shift started late or missed costs $0.05 for each started "
        "minute, at most $3.00 a shift.",
        "Now, for the same 2 employees: nothing is deducted for lateness.",
    )
    assert "\n".join(situation.governance) in _user(situation)


def test_a_ballot_without_effects_reads_as_before() -> None:
    situation = Situation.of(_observation(governed=True), NameBook.load(open_view()))
    assert situation.governance == (
        "Ballot 1 open until 09:00: enact lateness-fines; I have not voted",
    )


def test_a_changed_line_is_no_occasion_to_think() -> None:
    names = NameBook.load(open_view())
    said: list[dict[str, Any]] = [
        {"text": f"Now, for the same {n} employees: nothing is deducted for lateness.", "refs": []}
        for n in (2, 3)
    ]
    before, after = (
        Situation.of(_observation(governed=True, effects=[line]), names) for line in said
    )
    assert before.governance != after.governance
    assert feeling_due(felt_of(after), felt_of(before)) is None
    assert before.next == after.next, (
        "the next part of my day, the other thing a seat watches, is untouched"
    )

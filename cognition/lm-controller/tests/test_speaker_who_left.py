"""Words for somebody who is gone: who spoke stays known by name, and a try to answer them says that they are gone.

The case: Erin speaks to Carol and walks off before Carol answers. Carol's page said "Someone said to me", her answer to
Erin came back as "the person is not one I can talk to", and she said nearly the same sentence to Alice, who was asleep.
Nobody decides here whom the person speaks to next: they are told what is so, and answer anew.
"""

from __future__ import annotations

from dataclasses import replace

import pytest
from memory_fixtures import BOB, CAROL, open_view, seat_view
from memory_fixtures import named as learned
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId
from reporter_fixtures import settings
from test_conversation_guard import TALK_BOB, observation
from test_words_and_act import NOTHING, QUIET, World, answer

from mineworld_cognition.config import ControllerConfig
from mineworld_cognition.controller.choice import SocialChoice
from mineworld_cognition.controller.consult import ConsultInput
from mineworld_cognition.controller.consult_inputs import prepare, with_name
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger, build_request
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.situation import Person, Situation
from mineworld_cognition.controller.validate import End, validate
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.memory.scopes.stack import MemoryStack

ERIN = EntityId("7000000014")
OTTO = EntityId("7000000019")
GONE = "I did not say it: Erin Walsh is not here."
TO_ERIN = {"talk": "say", "to": "Erin Walsh", "words": "Enjoy your breakfast."}
TO_BOB = {"talk": "say", "to": "Bob", "words": "Enjoy your breakfast."}


def _heard(name: str | None = "Erin Walsh") -> Trigger:
    return Trigger(
        event=EventId("11"), kind="spoken_to", speaker=ERIN, words="I am off to eat.", name=name
    )


def _with(input: ConsultInput, *others: Person) -> ConsultInput:
    here = input.situation.model_copy(update={"present": (*input.situation.present, *others)})
    return replace(input, trigger=_heard(), situation=here)


def _consult(world: World, *others: Person, together: bool = True) -> None:
    from test_words_and_act import _two_part  # pyright: ignore[reportPrivateUsage]

    world.decide(replace(_with(_two_part(), *others), words_with_act=together))


def _happened(trigger: Trigger, situation: Situation) -> str:
    request = build_request(
        EntityKey("carol"), Persona(), situation, MemorySection(lines=()), trigger, ()
    )
    return request.messages[1].text.split("WHAT JUST HAPPENED\n", 1)[1]


def test_who_spoke_is_named_although_they_are_gone_and_the_page_says_that_they_are() -> None:
    situation = Situation.of(observation(TALK_BOB), NameBook.load(open_view()))
    assert _happened(_heard(), situation) == (
        "Erin Walsh said to me: <<<heard>>>I am off to eat.<<<end>>>\nErin Walsh is not here."
    )
    assert _happened(_heard(None), situation) == (
        "Someone said to me: <<<heard>>>I am off to eat.<<<end>>>\nWhoever said it is not here."
    )
    bob = Trigger(event=EventId("11"), kind="spoken_to", speaker=BOB, words="Hi.", name="Robert")
    assert _happened(bob, situation) == "Bob said to me: <<<heard>>>Hi.<<<end>>>"


def test_the_name_is_the_one_i_learned_and_nobody_else_is_named() -> None:
    with seat_view() as store:
        ingest(store, [learned(1, ERIN, "Erin Walsh")], EventId("1"))
        names = NameBook.load(store)
    assert with_name(names, _heard(None)).name == "Erin Walsh"
    stranger = _heard(None).model_copy(update={"speaker": CAROL})
    assert with_name(names, stranger).name is None


def test_words_for_somebody_who_left_come_back_with_that_and_may_be_dropped() -> None:
    world = World([answer(TO_ERIN, NOTHING), answer(QUIET)])
    _consult(world)
    assert world.log == ["ask", "ask"], "nothing was said to anybody"
    assert GONE in world.told()
    assert "unknown_person" not in world.told()


def test_a_farewell_to_somebody_who_left_is_told_the_same() -> None:
    world = World([answer(TO_ERIN | {"talk": "end"}, NOTHING), answer(QUIET)])
    _consult(world)
    assert world.log == ["ask", "ask"] and GONE in world.told()


def test_a_namesake_who_is_here_can_be_told_goodbye() -> None:
    # The Erin who spoke is gone; another Erin, with whom I am talking, is here.
    from test_words_and_act import _two_part  # pyright: ignore[reportPrivateUsage]

    page = _with(_two_part(), Person(label="Erin Walsh", entity=OTTO)).situation
    page = page.model_copy(update={"end_with": (*page.end_with, "Erin Walsh")})
    choice = SocialChoice(act="end", to="Erin Walsh", words="", offer=None, recalls=[])
    ended = validate(choice, page, MemorySection(lines=()), gone="Erin Walsh")
    assert isinstance(ended, End) and ended.to == OTTO


@pytest.mark.parametrize("here", [False, True])
def test_a_real_decision_knows_who_spoke_and_logs_the_name_only_when_they_are_not_here(
    here: bool,
) -> None:
    seen = observation(TALK_BOB)
    speaker = BOB if here else ERIN
    spoken = _heard(None).model_copy(update={"speaker": speaker})
    with seat_view() as store:
        ingest(store, [learned(1, ERIN, "Erin Walsh"), learned(2, BOB, "Bob")], EventId("2"))
        ready = prepare(
            seat=EntityKey("carol"),
            store=store,
            stack=MemoryStack(seat=EntityKey("carol"), scopes=()),
            controller=ControllerConfig(),
            fill_config=settings(),
            said_from=SaidFrom(),
            observation=seen,
            trigger=spoken,
            heard_at=seen.at,
        )
    asked = ready.consult
    page = _happened(asked.trigger, asked.situation)
    if here:
        assert page.startswith("Bob said to me: ") and "not here" not in page
        assert asked.trigger.name == "Bob", "he may leave while I think"
        assert "name" not in ready.decision.trigger.model_dump(mode="json")
    else:
        assert page.startswith("Erin Walsh said to me: ") and "Erin Walsh is not here." in page
        assert ready.decision.trigger.name == "Erin Walsh"


def test_the_person_may_still_choose_to_speak_to_somebody_else() -> None:
    world = World([answer(TO_ERIN, NOTHING), answer(TO_BOB)])
    _consult(world)
    assert world.log == ["ask", "ask", "talk"]
    assert world.sent[0].target == BOB


def test_somebody_who_is_here_and_cannot_be_talked_to_is_not_called_gone() -> None:
    otto = Person(label="Otto Brandt", entity=OTTO)
    world = World([answer(TO_ERIN | {"to": "Otto Brandt"}, NOTHING), answer(QUIET)])
    _consult(world, otto)
    assert "I did not say it: Otto Brandt is here, but I cannot talk to them now." in world.told()


def test_a_name_that_nobody_bears_is_not_repeated_as_a_person_who_left() -> None:
    world = World([answer(TO_ERIN | {"to": "Marco"}, NOTHING), answer(QUIET)])
    _consult(world)
    assert "Marco" not in world.told()


def test_the_answer_with_one_act_is_told_the_same() -> None:
    world = World(
        [
            '{"act": "say", "to": "Erin Walsh", "words": "Bye.", "offer": null, "recalls": []}',
            '{"act": "nothing", "to": null, "words": "", "offer": null, "recalls": []}',
        ]
    )
    _consult(world, together=False)
    assert GONE in world.told()
    assert "unknown_person" not in world.told()

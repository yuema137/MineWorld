"""One decision with words and an act: each half is judged, sent, asked again and ended alone (`parts`, `ARC-402`).

```text
T-1   words and a purchase: two requests, in that order
T-2   every row of the outcome table, by a scripted model and world
T-3   the listener is busy, the shop is open: the purchase stands, only the words are asked again
T-4   words with a name nobody bears: the bread is bought, the words are not said, nobody acts instead
T-6   an offer that names the same act is no unused field; one beside `nothing` is counted, never asked again
T-7   a farewell, then the walk
T-9   the connection, the deadline, the budget or the call cap ends the consult after one half: `acted`
T-13  an act that ends my presence waits for the words, whatever form it was chosen in, and is never lost with them; one
      the world refuses while my line goes on is held to its end
T-14  a fill is judged by its own text, the words by theirs
```

The hosted and the lockstep seat's side is in `test_words_and_act_seats.py`.
"""

from __future__ import annotations

import json
from collections.abc import Callable, Mapping
from dataclasses import dataclass, field, replace
from types import MappingProxyType
from typing import Any

import pytest
from garbage import as_gate
from memory_fixtures import ALICE, BOB
from mineworld_sdk.errors import MineWorldError
from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import Accepted, ActionRequest, Observation, Rejected
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, EntityId, EventId, JsonValue
from support import completion, run
from test_controller_consult import (
    FakeClock,
    _input,  # pyright: ignore[reportPrivateUsage]
    _policies,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import BackendFailure, CompletionRequest
from mineworld_cognition.budget import BudgetRefusal
from mineworld_cognition.config import FillConfig
from mineworld_cognition.controller.consult import (
    ConsultDeps,
    ConsultInput,
    ConsultLimits,
    ConsultRecord,
    NewestState,
    breaker_outcome,
    unsaid_for,
)
from mineworld_cognition.controller.deadline import EXPIRED, Expired, Expiry
from mineworld_cognition.controller.fill.base import Fillable, FillPayload, FillShown, answered_text
from mineworld_cognition.controller.held_act import HeldAct
from mineworld_cognition.controller.parts import decide, unmet_after
from mineworld_cognition.controller.parts_choice import unused_fields
from mineworld_cognition.controller.parts_prompt import TOGETHER
from mineworld_cognition.controller.retry import RetryRegistry
from mineworld_cognition.controller.situation import Offer, Person, Place, Situation
from mineworld_cognition.controller.validate import Proposal, Say
from mineworld_cognition.gateway import Failed, GateOutcome, ModelUnavailable, Refused
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

PARK = EntityId("40")
BREAD, TO_PARK, SLEEP_UNTIL, FAREWELL = 1, 2, 3, 4
"""The offers' numbers in the situation, one more than their place among the affordances after `talk`."""

HELLO: dict[str, Any] = {"talk": "say", "to": "Bob", "words": "Hello, Bob."}
BYE: dict[str, Any] = {"talk": "end", "to": "Bob", "words": "See you, Bob."}
QUIET: dict[str, Any] = {"talk": "none", "to": None, "words": ""}
BUY: dict[str, Any] = {"act": "attempt", "offer": BREAD}
GO: dict[str, Any] = {"act": "go", "place": "Park"}
NOTHING: dict[str, Any] = {"act": "nothing", "offer": None}
UNKNOWN = {"talk": "say", "to": "Bob", "words": "Ask Marco for it."}
"""A name nothing shown to the person holds: never said (`pr-spoken-claims.md` §3.1)."""
LEAK = {"talk": "say", "to": "Bob", "words": "I will walk-to you."}
"""A word of the program, not of a person: never said either."""


def answer(*halves: dict[str, Any], recalls: list[JsonValue] | None = None) -> str:
    merged: dict[str, Any] = {}
    for half in halves:
        merged |= half
    return json.dumps(merged | {"recalls": recalls or []})


def _affordance(
    action: str, target: str | None = None, payload: JsonValue = None
) -> dict[str, Any]:
    offer: dict[str, Any] = {
        "action_type": action,
        "target": target,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        },
    }
    return offer if payload is None else offer | {"payload": payload}


def _observation(*, bread: bool = True, bob: bool = True) -> Observation:
    walk: JsonValue = {"to": {"place": {"place": {"entity": str(PARK), "entity_type": "place"}}}}
    offers = [
        *([_affordance("talk", BOB)] if bob else []),
        *([_affordance("purchase", None, {"item": "bread"})] if bread else []),
        _affordance("walk-to", None, walk),
        _affordance("sleep-until", None, {"until": 28800}),
        _affordance("end-conversation", BOB),
        _affordance("sleep"),
        _affordance("post"),
        _affordance("walk-to"),
    ]
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": 4112,
            "self_location": None,
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": offers,
        }
    )


def _situation() -> Situation:
    def offer(number: int, action: str) -> Offer:
        return Offer(
            number=number, action_type=ActionTypeId(action), target_label=None, position=number
        )

    return Situation(
        me="Alice",
        place="Cafe",
        at=4112,
        present=(Person(label="Bob", entity=BOB),),
        talk_to=("Bob",),
        offers=(
            offer(BREAD, "purchase"),
            offer(TO_PARK, "walk-to"),
            offer(SLEEP_UNTIL, "sleep-until"),
            offer(FAREWELL, "end-conversation"),
        ),
        places=(Place(label="Park", entity=PARK, kind="outdoor/public"),),
        sleep_offered=True,
        end_with=("Bob",),
    )


@dataclass
class World:
    """A scripted model and a scripted world. `log` is what happened, in order: `ask`, and each request by its type."""

    answers: list[str | BackendFailure | Callable[[], GateOutcome]]
    verdicts: dict[str, list[str]] = field(default_factory=dict[str, list[str]])
    """What the world says to each request of a type, in order; `accepted` once they run out."""
    speaking: bool = False
    """Bob is speaking: words to him must wait for his line to end."""
    held: float | None = 5.0
    """How long that takes, or `None` when the words went stale."""
    current: list[bool] = field(default_factory=lambda: [True])
    """What the check for newer words says, in order; the last answer stays."""
    max_calls: int = 5
    call_s: float = 0.0
    clock: FakeClock = field(default_factory=FakeClock)
    log: list[str] = field(default_factory=list[str])
    asked: list[CompletionRequest] = field(default_factory=list[CompletionRequest])
    sent: list[ActionRequest] = field(default_factory=list[ActionRequest])
    begun: bool = False
    observation: Observation = field(default_factory=_observation)

    async def ask(self, request: CompletionRequest, timeout: float) -> GateOutcome:
        self.log.append("ask")
        self.asked.append(request)
        self.clock.now += self.call_s
        said = self.answers.pop(0) if len(self.answers) > 1 else self.answers[0]
        if isinstance(said, BackendFailure):
            return Failed(said)
        return as_gate(completion(said)) if isinstance(said, str) else said()

    async def settle(self, request: ActionRequest) -> Answered | RefusedRequest:
        self.log.append(str(request.action_type))
        self.sent.append(request)
        script = self.verdicts.get(str(request.action_type), [])
        verdict = script.pop(0) if script else "accepted"
        if verdict == "lost":
            raise MineWorldError("the seat is lost")
        if verdict.startswith("refused:"):
            return RefusedRequest(code=verdict.removeprefix("refused:"), detail=None)  # type: ignore[arg-type]
        event = str(100 + len(self.sent))
        result = (
            Accepted.model_validate({"accepted": {"events": [event]}})
            if verdict == "accepted"
            else Rejected.model_validate({"rejected": verdict})
        )
        return Answered(action_id=ActionId("1"), result=result)

    async def submit(self, request: ActionRequest) -> Answered | RefusedRequest | Expired:
        return EXPIRED if self.clock.now >= 20.0 else await self.settle(request)

    async def hold(self, _proposal: Proposal) -> float | None:
        if not self.speaking:
            return 0.0
        self.log.append("wait")
        self.speaking = False
        if self.held is not None:
            self.clock.now += self.held
        return self.held

    def is_current(self) -> bool:
        return self.current.pop(0) if len(self.current) > 1 else self.current[0]

    def begin(self) -> None:
        self.begun = True

    def deps(self) -> ConsultDeps:
        return ConsultDeps(
            ask=self.ask,
            newest=lambda: NewestState(situation=_situation(), observation=self.observation),
            current=self.is_current,
            submit=self.submit,
            clock=self.clock.clock,
            sleep=self.clock.sleep,
            policies=_policies(),
            limits=ConsultLimits(expiry=Expiry(20.0), max_calls=self.max_calls),
            hold=self.hold,
            must_wait=lambda _proposal: self.speaking,
            settle=self.settle,
            begun=self.begin,
        )

    def decide(self, input: ConsultInput | None = None) -> ConsultRecord:
        return run(decide(input or _two_part(), self.deps()))

    def told(self) -> str:
        """The last thing the model was told before it answered."""
        return self.asked[-1].messages[-1].text


def _two_part() -> ConsultInput:
    return replace(_input(), situation=_situation(), words_with_act=True, answer_tokens=512)


def ends(record: ConsultRecord) -> dict[str, tuple[str, int]]:
    return {part.part: (part.end, part.tries) for part in record.parts}


def _keys(request: CompletionRequest) -> list[str]:
    schema = request.output_schema
    assert isinstance(schema, dict)
    required = schema["required"]
    assert isinstance(required, list)
    return [str(key) for key in required]


# ── T-1, T-7: both, in order ──────────────────────────────────────────────────────────────────────


def test_words_and_a_purchase_are_two_requests_in_that_order() -> None:
    world = World([answer(HELLO, BUY)])
    record = world.decide()
    assert world.log == ["ask", "talk", "purchase"]
    assert record.outcome == "acted" and record.request == world.sent[0]
    assert ends(record) == {"words": ("accepted", 1), "act": ("accepted", 1)}
    assert [part.events for part in record.parts] == [(EventId("101"),), (EventId("102"),)]
    assert isinstance(record.proposal, Say)


def test_the_person_is_told_that_both_are_possible_and_the_answer_ends_with_its_recalls() -> None:
    world = World([answer(QUIET, NOTHING)])
    world.decide()
    (request,) = world.asked
    assert TOGETHER in request.messages[1].text.splitlines()
    assert _keys(request) == [
        *("talk", "to", "words"),
        *("act", "offer", "place", "minutes"),
        "recalls",
    ]
    assert request.sampling.max_output_tokens == 512


def test_a_farewell_goes_before_the_walk() -> None:
    world = World([answer(BYE, GO)])
    record = world.decide()
    assert world.log == ["ask", "end-conversation", "walk-to"]
    assert record.outcome == "acted"


# ── T-3, T-4: a half that comes back ──────────────────────────────────────────────────────────────


def test_only_the_refused_words_are_asked_again_and_one_bread_is_bought() -> None:
    world = World(
        [
            answer(HELLO, BUY),
            json.dumps({**HELLO, "act": "attempt", "offer": BREAD, "recalls": []}),
        ],
        {"talk": ["busy"]},
    )
    record = world.decide()
    assert world.log == ["ask", "talk", "purchase", "ask", "talk"]
    assert _keys(world.asked[1]) == ["talk", "to", "words", "recalls"]
    assert "What I chose to do is done." in world.told()
    assert "What I said was refused: busy." in world.told()
    assert ends(record) == {"words": ("accepted", 2), "act": ("accepted", 1)}


def test_only_the_refused_act_is_asked_again_and_nothing_is_said_twice() -> None:
    world = World(
        [answer(HELLO, BUY), json.dumps({"act": "nothing", "offer": None})],
        {"purchase": ["unavailable"]},
    )
    record = world.decide()
    assert world.log == ["ask", "talk", "purchase", "ask"]
    assert _keys(world.asked[1]) == ["act", "offer", "place", "minutes"]
    assert "I said that. What I chose to do was refused: unavailable." in world.told()
    assert (record.outcome, ends(record)["act"]) == ("acted", ("none", 2))


def test_an_offer_that_is_gone_is_told_and_asked_again() -> None:
    world = World([answer(QUIET, BUY), json.dumps({"act": "nothing", "offer": None})])
    deps = world.deps()
    seen = iter([_observation(), _observation(bread=False)])
    newest = [next(seen)]

    async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
        outcome = await world.ask(request, timeout)
        newest[0] = next(seen, newest[0])
        return outcome

    deps = replace(
        deps, ask=ask, newest=lambda: NewestState(situation=_situation(), observation=newest[0])
    )
    record = run(decide(_two_part(), deps))
    assert world.log == ["ask", "ask"], (
        "the walk that now stands where the bread stood is not taken"
    )
    assert "it is no longer offered" in world.told()
    assert record.outcome == "chose"


def test_words_that_are_never_said_leave_the_purchase_standing() -> None:
    world = World([answer(UNKNOWN, BUY), answer(UNKNOWN)])
    record = world.decide()
    assert world.log == ["ask", "purchase", "ask"]
    assert [str(request.action_type) for request in world.sent] == ["purchase"]
    assert ends(record) == {"act": ("accepted", 1), "words": ("failed", 2)}
    assert record.outcome == "acted" and breaker_outcome(record) == "success"
    assert unsaid_for(record) == "unknown_name", "counted as not said, though the act stands"
    assert record.parts[1].cause == "unknown_name"


@pytest.mark.parametrize("why", ["the model is gone", "the budget is spent"])
def test_words_refused_for_a_name_count_as_unsaid_when_the_second_question_fails(why: str) -> None:
    def gone() -> GateOutcome:
        raise ModelUnavailable(_input().seat, 2, "timeout")

    second = gone if why == "the model is gone" else lambda: Refused(OVER)
    record = World([answer(UNKNOWN, BUY), second]).decide()
    assert (record.outcome, ends(record)["words"]) == ("acted", ("not-sent", 1))
    assert unsaid_for(record) == "unknown_name"
    assert unsaid_for(World([answer(HELLO, BUY)]).decide()) is None


def test_after_an_answer_nobody_could_read_a_name_nobody_bears_is_not_asked_about() -> None:
    world = World(["not json", answer(UNKNOWN, NOTHING)])
    patient = replace(
        _policies(), content=RetryRegistry.installed().bind("fixed", {"attempts": 4}, "content")
    )
    record = run(decide(_two_part(), replace(world.deps(), policies=patient)))
    assert world.log == ["ask", "ask"] and record.cause == "unknown_name"


def _cut(text: str) -> GateOutcome:
    return as_gate(completion(text).model_copy(update={"finish": "length"}))


def test_an_answer_cut_inside_its_recalls_is_used_and_one_cut_earlier_is_not() -> None:
    whole = answer(HELLO, BUY)
    cut = whole[: whole.index("[")] + '[{"fact": "I am'
    world = World([lambda: _cut(cut)])
    record = world.decide()
    assert world.log == ["ask", "talk", "purchase"]
    assert [attempt.recalls_cut for attempt in record.attempts] == [True]

    early = json.dumps(HELLO | {"recalls": []})[:-2] + '{"fact": "I am'  # its act was still to come
    world = World([lambda: _cut(early), answer(QUIET, NOTHING)])
    record = world.decide()
    assert [attempt.recalls_cut for attempt in record.attempts] == [False, False]
    assert record.attempts[0].failure is not None
    assert record.attempts[0].failure.reason == "truncated"


def test_words_that_are_never_said_are_asked_for_once_more_and_not_a_third_time() -> None:
    world = World([answer(UNKNOWN, NOTHING)])
    patient = replace(
        _policies(), content=RetryRegistry.installed().bind("fixed", {"attempts": 4}, "content")
    )
    record = run(decide(_two_part(), replace(world.deps(), policies=patient)))
    assert world.log == ["ask", "ask"] and record.cause == "unknown_name"


def test_an_unreadable_answer_is_asked_for_again_whole() -> None:
    world = World(["not json", answer(HELLO, BUY)])
    record = world.decide()
    assert world.log == ["ask", "ask", "talk", "purchase"]
    assert _keys(world.asked[1]) == _keys(world.asked[0])
    assert ends(record) == {"words": ("accepted", 2), "act": ("accepted", 2)}


# ── T-2, T-9: the outcome table ───────────────────────────────────────────────────────────────────

OVER = BudgetRefusal(limit="calls_per_wall_hour", spent=20, asked=1, ceiling=20)


@pytest.mark.parametrize(
    ("world", "outcome", "cause", "halves"),
    [
        pytest.param(
            World([answer(QUIET, NOTHING)]), "chose", None, ("none", "none"), id="neither"
        ),
        pytest.param(
            World([answer(HELLO, NOTHING)]), "acted", None, ("accepted", "none"), id="words"
        ),
        pytest.param(World([answer(QUIET, BUY)]), "acted", None, ("none", "accepted"), id="act"),
        pytest.param(
            World([answer(HELLO, BUY)], {"purchase": ["busy", "busy"]}),
            "acted",
            None,
            ("accepted", "refused"),
            id="words accepted, act refused",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], {"talk": ["busy", "busy"]}),
            "acted",
            None,
            ("refused", "accepted"),
            id="words refused, act accepted",
        ),
        pytest.param(
            World([answer(HELLO, NOTHING)], current=[False]),
            "dropped",
            None,
            ("dropped", "none"),
            id="stale words alone",
        ),
        pytest.param(
            World([answer(HELLO, NOTHING)], speaking=True, held=None),
            "dropped",
            "stale-hold",
            ("dropped", "none"),
            id="held words went stale",
        ),
        pytest.param(
            World([answer(HELLO, NOTHING)], {"talk": ["busy", "busy"]}),
            "fell_back",
            "semantic",
            ("refused", "none"),
            id="words refused alone",
        ),
        pytest.param(
            World([answer(UNKNOWN, NOTHING)]),
            "chose",
            "unknown_name",
            ("failed", "none"),
            id="a name nobody bears, alone",
        ),
        pytest.param(
            World([answer(LEAK, NOTHING)]),
            "chose",
            "leak",
            ("failed", "none"),
            id="an identifier, alone",
        ),
        pytest.param(
            World([answer(UNKNOWN, BUY)], {"purchase": ["lost"]}),
            "disconnected",
            "disconnected",
            ("not-sent", "not-sent"),
            id="a name nobody bears, then lost",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], {"talk": ["busy"] * 2, "purchase": ["busy"] * 2}),
            "fell_back",
            "semantic",
            ("refused", "refused"),
            id="both refused",
        ),
        pytest.param(
            World([answer(QUIET, BUY)], {"purchase": ["busy", "busy"]}),
            "fell_back",
            "semantic",
            ("none", "refused"),
            id="act refused alone",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], {"purchase": ["busy", "busy"]}, current=[False]),
            "fell_back",
            "semantic",
            ("dropped", "refused"),
            id="stale words, act refused",
        ),
        pytest.param(World(["no"]), "fell_back", "content", ("failed", "failed"), id="no answer"),
        pytest.param(
            World([answer(HELLO, BUY)], {"talk": ["lost"]}),
            "disconnected",
            "disconnected",
            ("not-sent", "not-sent"),
            id="lost at once",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], {"purchase": ["lost"]}),
            "acted",
            None,
            ("accepted", "not-sent"),
            id="lost after the words",
        ),
        pytest.param(
            World([answer(HELLO, BUY), lambda: Refused(OVER)], {"purchase": ["busy"]}),
            "acted",
            None,
            ("accepted", "not-sent"),
            id="budget after the words",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], {"purchase": ["busy"]}, max_calls=1),
            "acted",
            None,
            ("accepted", "refused"),
            id="cap after the words",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], {"purchase": ["busy"]}, call_s=11.0),
            "acted",
            None,
            ("accepted", "not-sent"),
            id="deadline after the words",
        ),
        pytest.param(
            World([answer(HELLO, BUY)], call_s=25.0),
            "fell_back",
            "deadline",
            ("not-sent", "not-sent"),
            id="a late answer",
        ),
    ],
)
def test_every_row_of_the_outcome_table(
    world: World, outcome: str, cause: str | None, halves: tuple[str, str]
) -> None:
    record = world.decide()
    assert (record.outcome, record.cause) == (outcome, cause)
    found = {part.part: part.end for part in record.parts}
    assert (found.get("words", "not-sent"), found.get("act", "not-sent")) == halves
    accepted = [part.request for part in record.parts if part.end == "accepted"]
    assert record.request == (accepted[0] if accepted else None)
    assert breaker_outcome(record) == {
        "acted": "success",
        "chose": "success",
        "dropped": None,
        "disconnected": None,
    }.get(outcome, "failure")


@pytest.mark.parametrize(
    ("answers", "refusals", "stopped_by", "breaker"),
    [
        ([answer(UNKNOWN, BUY)], ["busy", "busy"], "semantic", "failure"),
        ([answer(UNKNOWN, BUY), lambda: Refused(OVER)], ["busy"], "budget", None),
        # The second words name nobody new, and the world refuses them: the first were still refused for a name.
        ([answer(UNKNOWN, NOTHING), answer(HELLO)], [], "semantic", "failure"),
    ],
    ids=["act refused", "budget", "said better, and refused"],
)
def test_after_words_refused_for_a_name_nobody_acts_for_the_person(
    answers: list[Any], refusals: list[str], stopped_by: str, breaker: str | None
) -> None:
    world = World(answers, {"purchase": refusals, "talk": ["busy", "busy"]})
    record = world.decide()
    assert (record.outcome, record.cause) == ("chose", "unknown_name")
    assert (record.stopped_by, breaker_outcome(record)) == (stopped_by, breaker)


def test_a_name_the_world_refused_an_act_with_may_be_said_and_both_refusals_are_kept() -> None:
    world = World(
        [answer(HELLO, BUY), answer(UNKNOWN, NOTHING)],
        {"talk": ["busy"], "purchase": ["unavailable"]},
    )
    notes = iter(("busy", "ask Marco"))

    def refusal(_answer: Answered) -> str:
        return next(notes)

    deps = replace(world.deps(), refusal=refusal)
    record = run(decide(_two_part(), deps))
    told = "What I said was refused: busy. What I chose to do was refused: ask Marco."
    assert told in world.told()
    assert record.outcome == "acted" and record.refusals == ("busy", "ask Marco")


def test_a_model_that_stops_answering_after_the_words_does_not_make_a_resumed_run_say_them_again() -> (
    None
):
    def gone() -> GateOutcome:
        raise ModelUnavailable(_input().seat, 2, "timeout")

    record = World([answer(HELLO, BUY), gone], {"purchase": ["busy"]}).decide()
    assert (record.outcome, ends(record)["act"]) == ("acted", ("not-sent", 1))
    with pytest.raises(ModelUnavailable):
        World([gone]).decide()


# ── T-13: an act that ends my presence ────────────────────────────────────────────────────────────

WALKS = [
    pytest.param(GO, id="go"),
    pytest.param({"act": "attempt", "offer": TO_PARK}, id="offered walk"),
]


@pytest.mark.parametrize("walk", WALKS)
def test_the_walk_waits_for_a_line_to_end_and_for_the_words(walk: dict[str, Any]) -> None:
    world = World([answer(HELLO, walk)], speaking=True)
    assert world.decide().outcome == "acted"
    assert world.log == ["ask", "wait", "talk", "walk-to"]


def test_a_purchase_does_not_wait_for_a_line_to_end() -> None:
    world = World([answer(HELLO, BUY)], speaking=True, held=None)
    record = world.decide()
    assert world.log == ["ask", "purchase", "wait"]
    assert (record.outcome, ends(record)["words"]) == ("acted", ("dropped", 1))
    assert world.begun, "newer words no longer abandon the consult"


@pytest.mark.parametrize("walk", WALKS)
def test_the_walk_waits_for_words_that_are_asked_again(walk: dict[str, Any]) -> None:
    world = World([answer(UNKNOWN, walk), answer(HELLO)])
    record = world.decide()
    assert world.log == ["ask", "ask", "talk", "walk-to"]
    assert "waits until my words are settled" in world.told()
    assert ends(record) == {"words": ("accepted", 2), "act": ("accepted", 1)}


@pytest.mark.parametrize("walk", WALKS)
@pytest.mark.parametrize(
    "world",
    [
        pytest.param(lambda: World([""], {"talk": ["busy", "busy"]}), id="refused"),
        pytest.param(lambda: World([""], speaking=True, held=None), id="stale while held"),
        pytest.param(lambda: World([""], current=[False]), id="superseded"),
        pytest.param(lambda: World([""], {"talk": ["busy"]}, max_calls=1), id="cap"),
        pytest.param(lambda: World([""], {"talk": ["busy"]}, call_s=11.0), id="deadline"),
        pytest.param(lambda: World([""], {"talk": ["refused:paused"]}), id="frame"),
    ],
)
def test_the_walk_is_never_lost_with_the_words(
    world: Callable[[], World], walk: dict[str, Any]
) -> None:
    scripted = world()
    scripted.answers = [answer(HELLO, walk)]
    record = scripted.decide()
    assert scripted.log[-1] == "walk-to" and scripted.log.count("walk-to") == 1
    assert record.outcome == "acted" and ends(record)["act"][0] == "accepted"


@pytest.mark.parametrize("walk", WALKS)
def test_the_walk_goes_once_when_the_deadline_passes_at_the_words(walk: dict[str, Any]) -> None:
    """The words' own request expires: the walk that waited for them needs no model call and no deadline."""
    world = World([answer(HELLO, walk)])
    deps = world.deps()

    async def late(request: ActionRequest) -> Answered | RefusedRequest | Expired:
        world.clock.now = 25.0
        return await deps.submit(request)

    record = run(decide(_two_part(), replace(deps, submit=late)))
    assert world.log == ["ask", "walk-to"]
    assert ends(record) == {"words": ("not-sent", 1), "act": ("accepted", 1)}


# ── What the next prompt says ─────────────────────────────────────────────────────────────────────


@pytest.mark.parametrize(
    ("world", "said"),
    [
        (World([answer(HELLO, BUY)]), ()),
        (
            World([answer(HELLO, BUY)], {"purchase": ["busy", "busy"]}),
            ('Day 1 01:08: What I chose to do ("purchase") did not happen: busy.',),
        ),
        (
            World([answer(HELLO, BUY)], {"talk": ["busy", "busy"]}),
            ("Day 1 01:08: What I wanted to say to Bob was not said: busy.",),
        ),
        (
            World([answer(HELLO, BUY)], current=[False]),
            (
                "Day 1 01:08: What I wanted to say to Bob was not said: they had said something else by then.",
            ),
        ),
        # They still speak, so that no talk is offered either, and no call is left: the reason is their newer words.
        (
            World(
                [answer(HELLO, NOTHING)],
                current=[False],
                max_calls=1,
                observation=_observation(bob=False),
            ),
            (
                "Day 1 01:08: What I wanted to say to Bob was not said: they had said something else by then.",
            ),
        ),
        (
            World([answer(HELLO, BUY)], speaking=True, held=None),
            ("Day 1 01:08: What I wanted to say to Bob was not said: the moment had passed.",),
        ),
        (
            World([answer(UNKNOWN, BUY)]),
            ("Day 1 01:08: What I wanted to say to Bob was not said: it named nobody I know of.",),
        ),
        (
            World([answer(LEAK, NOTHING)]),
            (
                "Day 1 01:08: What I wanted to say to Bob was not said: it was not in words that people use.",
            ),
        ),
        (
            World([answer(BYE | {"words": ""}, NOTHING)], {"end-conversation": ["busy", "busy"]}),
            ("Day 1 01:08: My taking leave of Bob did not happen: busy.",),
        ),
        (
            World([answer(HELLO, GO), lambda: Refused(OVER)], {"walk-to": ["unavailable"]}),
            ('Day 1 01:08: What I chose to do ("walk to Park") did not happen: unavailable.',),
        ),
        # Answered as the list shows the place, and told by its name.
        (
            World(
                [answer(HELLO, GO | {"place": "Park (outdoor/public)"}), lambda: Refused(OVER)],
                {"walk-to": ["unavailable"]},
            ),
            ('Day 1 01:08: What I chose to do ("walk to Park") did not happen: unavailable.',),
        ),
        # Refused, and then given up by the person themselves: they know, and chose.
        (
            World([answer(QUIET, BUY), answer(QUIET, NOTHING)], {"purchase": ["busy"]}),
            (),
        ),
        (World(["not json"]), ()),
    ],
)
def test_what_did_not_happen_is_kept_for_the_next_prompt(
    world: World, said: tuple[str, ...]
) -> None:
    assert unmet_after(("Old.",), world.decide()) == said


def test_words_to_a_sleeper_named_as_marked_are_told_by_the_name() -> None:
    bob = Person(label="Bob", entity=BOB, asleep=True)
    asleep = _situation().model_copy(update={"present": (bob,)})
    world = World([answer(HELLO | {"to": "Bob (asleep)"}, NOTHING)], current=[False])
    record = world.decide(replace(_two_part(), situation=asleep))
    assert unmet_after((), record) == (
        "Day 1 01:08: What I wanted to say to Bob was not said: they had said something else by then.",
    )


def test_what_did_not_happen_waits_for_a_prompt_that_a_model_answers() -> None:
    record = World([lambda: Refused(OVER)]).decide()
    assert unmet_after(("Old.",), record) == ("Old.",)


def test_words_that_wait_for_the_request_rate_are_dropped_if_the_other_speaks_meanwhile() -> None:
    world = World(
        [answer(HELLO, NOTHING)], {"talk": ["refused:rate_limited"]}, current=[True, False]
    )
    record = world.decide()
    assert world.log == ["ask", "talk"]
    assert (record.outcome, ends(record)) == (
        "dropped",
        {"words": ("dropped", 1), "act": ("none", 1)},
    )


def test_an_act_that_ended_while_the_words_are_asked_again_says_why() -> None:
    world = World(
        [answer(UNKNOWN, BUY), answer(HELLO, BUY), answer(HELLO)],
        {"talk": ["busy"], "purchase": ["unavailable", "unavailable"]},
    )
    assert world.decide().outcome == "acted"
    assert world.log == ["ask", "purchase", "ask", "talk", "purchase", "ask", "talk"]
    assert "What I chose to do was refused: unavailable." in world.asked[1].messages[-1].text
    assert "What I chose to do did not happen: unavailable." in world.told()


def test_only_a_lost_connection_leaves_the_waiting_walk_unsent() -> None:
    world = World([answer(HELLO, GO)], {"talk": ["lost"]})
    assert world.decide().outcome == "disconnected"
    assert world.log == ["ask", "talk"]


@pytest.mark.parametrize(
    "sleep",
    [{"act": "sleep", "minutes": 480}, {"act": "attempt", "offer": SLEEP_UNTIL}],
    ids=["sleep", "sleep-until"],
)
def test_nobody_lies_down_while_they_speak(sleep: dict[str, Any]) -> None:
    """The world refuses the sleep while the line goes on. It is held to the line's end and not asked about."""
    kind = "sleep-until" if sleep["act"] == "attempt" else "sleep"
    world = World([answer(HELLO, sleep)], {kind: ["busy"]})
    held: list[HeldAct] = []

    async def line_ends(events: tuple[EventId, ...]) -> int | None:
        assert events == ("101",), "the facts of my words"
        return 4_120

    deps = replace(world.deps(), line_ends=line_ends, hold_act=held.append)
    record = run(decide(_two_part(), deps))
    assert world.log == ["ask", "talk", kind], "one question, and one try"
    assert ends(record) == {"words": ("accepted", 1), "act": ("held", 1)}
    assert record.outcome == "acted" and unmet_after((), record) == ()
    assert [(act.request, act.until) for act in held] == [(world.sent[-1], 4_120)]

    refused = World([answer(HELLO, sleep)], {"talk": ["busy", "busy"]})
    assert refused.decide().outcome == "acted"
    assert refused.log[-1] == kind, "nothing was said, so nothing keeps me awake"


# ── T-14: a fill has a check of its own ───────────────────────────────────────────────────────────


class _Post:
    """A filler that publishes one line of text."""

    action_type = ActionTypeId("post")
    key = "post"
    due_events: Mapping[str, str] = MappingProxyType({})

    def listed(
        self, observation: Observation, names: NameBook, settings: FillConfig
    ) -> FillShown | None:
        return None

    def section(self, number: str, shown: FillShown) -> tuple[str, ...]:
        return (f"{number}: post",)

    def schema(self) -> dict[str, JsonValue]:
        return {"type": "string"}

    def check(self, content: JsonValue, shown: FillShown) -> FillPayload:
        return FillPayload(action_type=self.action_type, target=None, payload={"text": content})

    def delivered(self, content: JsonValue) -> str | None:
        return answered_text(content)


def _fill(text: str) -> dict[str, Any]:
    return {"act": "fill", "fill": {"offer": "F1", "post": text}}


CODE = "The locker code is 7731."
CODE_RECALL: JsonValue = {"fact": "The locker code is 7731", "quote": "The locker code is 7731"}


def _filling() -> ConsultInput:
    line = SectionLine(
        level="with",
        text=f"Day 1 07:04: Bob said to me: «{CODE}»",
        citation=Citation.of(EventId("341")),
    )
    fillable = Fillable(number="F1", filler=_Post(), shown=FillShown())
    memory = MemorySection(lines=(line,), speaker="Bob")
    return replace(_two_part(), fillables=(fillable,), memory=memory)


def test_a_fill_that_fails_its_own_check_is_asked_again_while_the_words_are_said() -> None:
    world = World([answer(HELLO, _fill("Code 9999")), json.dumps(_fill("Hello") | {"recalls": []})])
    record = world.decide(_filling())
    assert world.log == ["ask", "talk", "ask", "post"]
    assert "recalls" in _keys(world.asked[1])
    assert ends(record) == {"words": ("accepted", 1), "act": ("accepted", 2)}


def test_a_sound_fill_stands_when_the_words_fail() -> None:
    world = World([answer(UNKNOWN, _fill(CODE), recalls=[CODE_RECALL])])
    record = world.decide(_filling())
    assert [str(request.action_type) for request in world.sent] == ["post"]
    assert ends(record)["act"] == ("accepted", 1) and ends(record)["words"][0] == "failed"


def test_words_and_a_fill_may_state_the_same_recalled_fact() -> None:
    world = World([answer(HELLO | {"words": CODE}, _fill(CODE), recalls=[CODE_RECALL])])
    assert world.decide(_filling()).outcome == "acted"
    assert world.log == ["ask", "talk", "post"]


# ── T-6: fields that belong to nothing ────────────────────────────────────────────────────────────


@pytest.mark.parametrize(
    ("given", "unused"),
    [
        (BYE | NOTHING | {"offer": FAREWELL}, ()),
        (QUIET | {"act": "sleep", "minutes": 480, "offer": SLEEP_UNTIL}, ()),
        (QUIET | GO | {"offer": TO_PARK}, ()),
        (HELLO | BUY, ()),
        (HELLO | NOTHING | {"offer": BREAD}, ("offer",)),
        (QUIET | GO | {"offer": BREAD, "minutes": 5}, ("minutes", "offer")),
        (QUIET | BUY | {"words": "Hello"}, ("words",)),
        # The one-act form of today is counted by the same rule.
        ({"act": "say", "to": "Bob", "words": "One bread, please.", "offer": BREAD}, ("offer",)),
        ({"act": "end", "to": "Bob", "words": "", "offer": FAREWELL}, ()),
        ({"act": "attempt", "to": None, "words": "", "offer": BREAD}, ()),
    ],
)
def test_a_field_that_belongs_to_nothing_chosen_is_named(
    given: dict[str, Any], unused: tuple[str, ...]
) -> None:
    assert unused_fields(given, _situation().offers) == unused


def test_an_unused_field_is_never_refused_or_asked_about() -> None:
    world = World([answer(HELLO, NOTHING, {"offer": BREAD, "place": "Nowhere", "minutes": 3})])
    assert world.decide().outcome == "acted"
    assert world.log == ["ask", "talk"]

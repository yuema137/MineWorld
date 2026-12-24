"""One recall per stated fact, value-checked against the line and the words (`pr-dialogue-b2-fact-recalls.md`).

`validate` applies C1 to C4 to an answer; `consult` re-asks a failing answer once and otherwise finishes it under §5 (the
digit safety rule). The memory is the luna gate's turn-7 section (`fixtures/luna_turn7_memory.json`): #284 states the
code CSK-9106 and the old place, #340 is the correction ("…at the harbour… Same locker code."). Expected tokens and
outcomes are literals read off that fixture by hand.

C3 and C4 read what an act delivers to other people (`Proposal.delivered`, coordinator 2026-12-06): a `say`'s words,
and a fill's text as its filler declares it (`Filler.delivered`, by default every value the model answered). A `go`,
`sleep`, `attempt`, `nothing` or an `end` without words says nothing to anybody, so its citations never refuse it
(operator 2026-12-23, #881): a failing recall is left out and recorded.
"""

from __future__ import annotations

import json
from collections.abc import Mapping
from pathlib import Path
from types import MappingProxyType

import pytest
from garbage import as_gate
from memory_fixtures import ALICE, BOB, CAFE
from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import Accepted, ActionRequest, Observation
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, EntityKey, EventId, JsonValue
from support import run

from mineworld_cognition.backend.model import Completion, CompletionRequest, Usage
from mineworld_cognition.config import BUNDLED_RETRY, FillConfig
from mineworld_cognition.controller.choice import ContentFailure, SocialChoice, parse_choice
from mineworld_cognition.controller.consult import (
    ConsultDeps,
    ConsultInput,
    ConsultLimits,
    ConsultRecord,
    LayerPolicies,
    NewestState,
    consult,
)
from mineworld_cognition.controller.deadline import Expired, Expiry
from mineworld_cognition.controller.fill.base import (
    Fillable,
    FillPayload,
    FillShown,
    answered_text,
)
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.retry import BoundRetry, RetryRegistry
from mineworld_cognition.controller.situation import Offer, Person, Place, Situation
from mineworld_cognition.controller.validate import (
    Attempt,
    End,
    Fill,
    Go,
    Nothing,
    Say,
    Sleep,
    Unattributed,
    validate,
)
from mineworld_cognition.gateway import GateOutcome
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine

FIXTURES = Path(__file__).parent / "fixtures"
VERA = BOB
LAST = "Where is my bag now, and what is my locker code?"
CODE_QUOTE = "Please remember this: my locker code is CSK-9106"
PLACE_QUOTE = "Correction: my bag is now at the harbour, not the theatre."
MENTION_QUOTE = "my bag is now at the harbour, not the theatre. Same locker code."
RIGHT_WORDS = "Your bag is at the harbour, and your locker code is CSK-9106."


def _memory() -> MemorySection:
    raw = json.loads((FIXTURES / "luna_turn7_memory.json").read_text(encoding="utf-8"))
    return MemorySection.model_validate_json(json.dumps(raw["memory"]))


def _situation(places: tuple[Place, ...] = ()) -> Situation:
    return Situation(
        me="Alice Moreau",
        place="cafe/public",
        at=25912,
        present=(Person(label="Vera Lindgren", entity=VERA),),
        talk_to=("Vera Lindgren",),
        offers=(),
        places=places,
    )


def _open_situation() -> Situation:
    """`_situation` with one offer, a place to walk to, sleep, and a conversation to end."""
    offer = Offer(number=1, action_type=ActionTypeId("eat"), target_label=None, position=0)
    return _situation((Place(label="Park", entity=CAFE),)).model_copy(
        update={"offers": (offer,), "sleep_offered": True, "end_with": ("Vera Lindgren",)}
    )


def _text(act: str, words: str, *recalls: tuple[str, str], **more: JsonValue) -> str:
    cited: list[JsonValue] = [{"fact": fact, "quote": quote} for fact, quote in recalls]
    to = "Vera Lindgren" if act == "say" else None
    answer: dict[str, JsonValue] = {
        "act": act,
        "to": to,
        "words": words,
        "offer": None,
        "recalls": cited,
    }
    answer.update(more)
    return json.dumps(answer)


def _parsed(text: str, *, fillers: bool = False) -> SocialChoice:
    parsed = parse_choice(
        Completion(
            text=text,
            finish="complete",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        ),
        fillers=fillers,
    )
    assert isinstance(parsed, SocialChoice), parsed
    return parsed


def _say(words: str, *recalls: tuple[str, str], heard: str = LAST) -> object:
    return validate(_parsed(_text("say", words, *recalls)), _situation(), _memory(), heard=heard)


# --- validate: C1 to C4 --------------------------------------------------------------------------------------------


def test_the_turn_7_answer_cites_each_fact_by_the_line_that_states_it() -> None:
    """§3's table: the place from #340, the code from #284; both supported, so both are recalls."""
    outcome = _say(
        RIGHT_WORDS,
        ("Your bag is at the harbour", PLACE_QUOTE),
        ("Your locker code is CSK-9106", CODE_QUOTE),
    )
    assert isinstance(outcome, Say), outcome
    assert outcome.recalls == ("[#340]", "[#284]")
    assert [(q.outcome, q.resolved) for q in outcome.quoted] == [
        ("resolved", "[#340]"),
        ("resolved", "[#284]"),
    ]


def test_the_code_quoted_from_the_mention_only_correction_is_unsupported_and_unsafe() -> None:
    """The luna failure (§11.28): the code attributed to "Same locker code". C1 holds (code), C2 fails (csk, 9106)."""
    outcome = _say(
        RIGHT_WORDS,
        ("Your bag is at the harbour", PLACE_QUOTE),
        ("Your locker code is CSK-9106", MENTION_QUOTE),
    )
    assert isinstance(outcome, Unattributed)
    assert outcome.failure.reason == "unsupported_fact"
    assert "9106, csk" in outcome.failure.detail
    assert outcome.kept is None, "a digit-bearing value no line supports hands the act back"
    assert outcome.checked.recalls == ("[#340]",)
    assert [q.outcome for q in outcome.checked.quoted] == ["resolved", "value_missing"]


def test_the_value_is_checked_against_the_resolved_line_not_the_quote() -> None:
    """The quote holds no digit; the line it resolves to (#284) does: supported."""
    outcome = _say(
        "Your locker code is CSK-9106.",
        ("Your locker code is CSK-9106", "Please remember this: my locker code"),
    )
    assert isinstance(outcome, Say) and outcome.recalls == ("[#284]",), outcome


def test_a_confirmation_is_refused_on_a_mention_only_line_and_kept_without_its_recall() -> None:
    """M1: the question holds the place, so the fact has no value token; C1 still needs the line to name it."""
    mention = SectionLine(
        level="with",
        text="Day 1 07:04: Vera Lindgren said to me: «Same locker code as before.»",
        citation=Citation.of(EventId("341")),
    )
    memory = MemorySection(lines=(*_memory().lines, mention), speaker="Vera Lindgren")
    heard = "Is my bag at the harbour?"
    answer = _parsed(
        _text(
            "say",
            "Yes, your bag is at the harbour.",
            ("Your bag is at the harbour", "Same locker code as before"),
        )
    )
    outcome = validate(answer, _situation(), memory, heard=heard)
    assert isinstance(outcome, Unattributed) and outcome.failure.reason == "unsupported_fact"
    assert outcome.kept is not None and outcome.kept.recalls == ()
    assert [q.outcome for q in outcome.checked.quoted] == ["value_missing"]
    confirmed = validate(
        _parsed(
            _text(
                "say",
                "Yes, your bag is at the harbour.",
                ("Your bag is at the harbour", PLACE_QUOTE),
            )
        ),
        _situation(),
        memory,
        heard=heard,
    )
    assert isinstance(confirmed, Say) and confirmed.recalls == ("[#340]",)
    assert confirmed.quoted[0].outcome == "no_value", "supported by C1 alone; never valid for (e)"


def test_a_fact_the_words_do_not_say_is_fact_not_said() -> None:
    """C3 (H1): a descriptive fact the words do not state; no digit, so the answer is kept without it."""
    outcome = _say("Your bag is safe with me.", ("Your bag is at the harbour", PLACE_QUOTE))
    assert isinstance(outcome, Unattributed) and outcome.failure.reason == "fact_not_said"
    assert outcome.kept is not None and outcome.kept.recalls == ()
    assert outcome.checked.quoted[0].outcome == "fact_not_said"


def test_a_cited_code_the_words_replace_with_another_number_is_never_spoken() -> None:
    """H1's counterexample: the fact cites #284 for CSK-9106, the words say 1234. C3 fails and C4 (1234) fails."""
    outcome = _say("Your code is 1234.", ("Your code is CSK-9106", CODE_QUOTE))
    assert isinstance(outcome, Unattributed) and outcome.failure.reason == "fact_not_said"
    assert "your words say 1234" in outcome.failure.detail
    assert outcome.kept is None


def test_an_uncovered_spoken_number_is_uncovered_value() -> None:
    """C4 alone: the code is cited and said; "77" is spoken and cited by nothing."""
    outcome = _say(
        "Your locker code is CSK-9106, locker 77.",
        ("Your locker code is CSK-9106", CODE_QUOTE),
    )
    assert isinstance(outcome, Unattributed) and outcome.failure.reason == "uncovered_value"
    assert "77" in outcome.failure.detail and outcome.kept is None


def test_a_go_keeps_a_supported_recall_no_words_say() -> None:
    """A `go` delivers no words. A supported "meet at 9" recall stands although no words say it, and a number in the
    ignored `words` is not checked."""
    meeting = SectionLine(
        level="with",
        text="Day 1 07:04: Vera Lindgren said to me: «Let us meet at 9 at the park.»",
        citation=Citation.of(EventId("342")),
    )
    memory = MemorySection(lines=(*_memory().lines, meeting), speaker="Vera Lindgren")
    park = Place(label="Park", entity=CAFE)
    answer = _parsed(
        _text(
            "go",
            "See you at 10",
            ("We meet at 9 at the park", "Let us meet at 9 at the park"),
            place="Park",
            amount=None,
        )
    )
    outcome = validate(answer, _situation((park,)), memory, heard="Shall we go?")
    assert isinstance(outcome, Go), outcome
    assert outcome.recalls == ("[#342]",) and outcome.delivered() is None


HUNGRY = ("I am famished at 199 of 2000 kcal", "Hunger: famished")
"""Copied from the prompt's own `How I feel`, which no memory line holds; the fact holds digits."""
MENTION = ("Your locker code is CSK-9106", MENTION_QUOTE)
"""Quotes a line that does not state the code."""


@pytest.mark.parametrize(
    ("act", "more", "kind"),
    [
        ("attempt", {"offer": 1}, Attempt),
        ("go", {"place": "Park"}, Go),
        ("sleep", {"minutes": 480}, Sleep),
        ("nothing", {}, Nothing),
        ("end", {"to": "Vera Lindgren"}, End),
    ],
)
def test_an_act_that_says_nothing_is_not_refused_for_its_citations(
    act: str, more: dict[str, JsonValue], kind: type
) -> None:
    """#881, the famished person who quotes "Hunger: famished" and buys food: the act stands with the recall that holds,
    and the two that fail are recorded, not cited, digits or not."""
    outcome = validate(
        _parsed(
            _text(act, "", HUNGRY, MENTION, ("The bag is at the harbour", PLACE_QUOTE), **more)
        ),
        _open_situation(),
        _memory(),
        heard=LAST,
    )
    assert isinstance(outcome, kind), outcome
    assert not isinstance(outcome, Unattributed | ContentFailure)
    assert outcome.recalls == ("[#340]",)
    assert [q.outcome for q in outcome.quoted] == ["no_line", "value_missing", "resolved"]


@pytest.mark.parametrize("act", ["say", "end"])
def test_the_same_citations_still_refuse_an_act_with_words(act: str) -> None:
    """The other side of #881: with words, a `say` or an `end` is refused and handed back as before."""
    outcome = validate(
        _parsed(_text(act, "I am famished.", HUNGRY, MENTION, to="Vera Lindgren")),
        _open_situation(),
        _memory(),
        heard=LAST,
    )
    assert isinstance(outcome, Unattributed) and outcome.failure.reason == "unsupported_fact"
    assert outcome.kept is None and outcome.checked.recalls == ()
    assert outcome.failure.detail.startswith(
        'recall 1 ("I am famished at 199 of 2000 kcal"): its quote names no memory line of what someone told you;'
        " quote the line that states it; recall 2"
    )


def test_a_malformed_recall_still_refuses_an_act_that_says_nothing() -> None:
    """The answer's shape is not a citation's truth: `malformed_recall` holds for every act."""
    answer = _parsed(_text("nothing", "", recalls=[{"quote": "Hunger: famished"}]))
    outcome = validate(answer, _situation(), _memory(), heard=LAST)
    assert isinstance(outcome, ContentFailure) and outcome.reason == "malformed_recall"


class _MessageFiller:
    """A filler that publishes what the model writes (a test double of a notice with free text): its `delivered` is
    the protocol's default, `answered_text`."""

    action_type = ActionTypeId("post-message")
    key = "message"
    due_events: Mapping[str, str] = MappingProxyType({})

    def listed(
        self, observation: Observation, names: NameBook, settings: FillConfig
    ) -> FillShown | None:
        return FillShown()

    def section(self, number: str, shown: FillShown) -> tuple[str, ...]:
        return (f'{number}. post-message: "message": {{"text": <what the notice says>}}',)

    def schema(self) -> dict[str, JsonValue]:
        return {
            "type": ["object", "null"],
            "additionalProperties": False,
            "required": ["text"],
            "properties": {"text": {"type": "string"}},
        }

    def check(self, content: JsonValue, shown: FillShown) -> FillPayload | ContentFailure:
        if not isinstance(content, dict) or not isinstance(content.get("text"), str):
            return ContentFailure(reason="schema", detail="fill.message: text")
        return FillPayload(
            action_type=self.action_type, target=None, payload={"text": content["text"]}
        )

    def delivered(self, content: JsonValue) -> str | None:
        return answered_text(content)


MESSAGE = Fillable(number="F1", filler=_MessageFiller(), shown=FillShown())


def _notice(text: str, *recalls: tuple[str, str]) -> str:
    return _text("fill", "", *recalls, fill={"offer": "F1", "message": {"text": text}})


class _SilentFiller(_MessageFiller):
    """A filler that publishes, but declares no delivered text, as publish-notice does."""

    def delivered(self, content: JsonValue) -> str | None:
        return None


def test_a_fill_is_judged_by_its_citations_even_when_it_declares_no_text() -> None:
    """A fill publishes something, so #881's rule does not reach it."""
    silent = Fillable(number="F1", filler=_SilentFiller(), shown=FillShown())
    outcome = validate(
        _parsed(_notice("Lunch at noon", MENTION), fillers=True),
        _situation(),
        _memory(),
        (silent,),
        heard=LAST,
    )
    assert isinstance(outcome, Unattributed) and outcome.failure.reason == "unsupported_fact"
    assert outcome.kept is None


def test_a_published_text_with_an_uncited_number_is_refused_and_a_cited_one_stands() -> None:
    """A fill delivers its filler's text: C4 refuses an uncited digit in it; the same text citing the line stands."""
    bare = validate(
        _parsed(_notice("Locker code CSK-9106 for Vera"), fillers=True),
        _situation(),
        _memory(),
        (MESSAGE,),
        heard="Post the code, please.",
    )
    assert isinstance(bare, Unattributed) and bare.failure.reason == "uncovered_value"
    assert bare.kept is None
    cited = validate(
        _parsed(
            _notice(
                "Locker code CSK-9106 for Vera", ("Vera's locker code is CSK-9106", CODE_QUOTE)
            ),
            fillers=True,
        ),
        _situation(),
        _memory(),
        (MESSAGE,),
        heard="Post the code, please.",
    )
    assert isinstance(cited, Fill) and cited.recalls == ("[#284]",), cited


# --- consult: one re-ask, then §5 --------------------------------------------------------------------------------


class _Clock:
    def __init__(self) -> None:
        self.now = 0.0

    def clock(self) -> float:
        return self.now

    async def sleep(self, seconds: float) -> None:
        self.now += seconds


def _bound(layer: str) -> BoundRetry:
    default = BUNDLED_RETRY[layer]  # type: ignore[index]
    return RetryRegistry.installed().bind(default.policy, dict(default.parameters), layer)


def _observation() -> Observation:
    talk = {
        "action_type": "talk",
        "target": VERA,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        },
    }
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": 25912,
            "self_location": None,
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": [talk],
        }
    )


class _Model:
    """Answers each call with the next scripted text, and keeps every request it was sent."""

    def __init__(self, *answers: str) -> None:
        self.answers = list(answers)
        self.requests: list[CompletionRequest] = []

    async def ask(self, request: CompletionRequest, timeout: float) -> GateOutcome:
        self.requests.append(request)
        text = self.answers[min(len(self.requests), len(self.answers)) - 1]
        return as_gate(
            Completion(
                text=text,
                finish="complete",
                usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
            )
        )


def _consult(
    model: _Model,
    *,
    max_calls: int = 2,
    affordable: bool = True,
    submitted: list[ActionRequest] | None = None,
    fillables: tuple[Fillable, ...] = (),
) -> ConsultRecord:
    clock = _Clock()
    state = NewestState(situation=_situation(), observation=_observation())

    async def submit(request: ActionRequest) -> Answered | RefusedRequest | Expired:
        if submitted is not None:
            submitted.append(request)
        return Answered(
            action_id=ActionId("1"), result=Accepted.model_validate({"accepted": {"events": []}})
        )

    deps = ConsultDeps(
        ask=model.ask,
        newest=lambda: state,
        current=lambda: True,
        submit=submit,
        clock=clock.clock,
        sleep=clock.sleep,
        policies=LayerPolicies(
            transport=_bound("transport"), content=_bound("content"), semantic=_bound("semantic")
        ),
        limits=ConsultLimits(expiry=Expiry(20.0), max_calls=max_calls),
        affordable=lambda _request: affordable,
    )
    given = ConsultInput(
        seat=EntityKey("alice"),
        persona=Persona(),
        situation=_situation(),
        memory=_memory(),
        trigger=Trigger(event=EventId("370"), kind="spoken_to", speaker=VERA, words=LAST),
        fillables=fillables,
    )
    return run(consult(given, deps))


MENTION_ANSWER = _text(
    "say",
    RIGHT_WORDS,
    ("Your bag is at the harbour", PLACE_QUOTE),
    ("Your locker code is CSK-9106", MENTION_QUOTE),
)
RIGHT_ANSWER = _text(
    "say",
    RIGHT_WORDS,
    ("Your bag is at the harbour", PLACE_QUOTE),
    ("Your locker code is CSK-9106", CODE_QUOTE),
)
VAGUE_ANSWER = _text(
    "say", "Your bag is safe with me.", ("Your bag is at the harbour", PLACE_QUOTE)
)


def test_a_mention_only_code_is_reasked_once_with_its_reason_and_the_second_answer_acts() -> None:
    """§8.3 (i), offline: two calls; the re-ask names the fact, the check and what the line lacks."""
    model = _Model(MENTION_ANSWER, RIGHT_ANSWER)
    record = _consult(model)
    assert record.outcome == "acted" and len(model.requests) == 2
    assert [(a.layer, a.failure.reason if a.failure else None) for a in record.attempts] == [
        ("content", "unsupported_fact"),
        ("none", None),
    ]
    reask = model.requests[1].messages[-1].text
    assert reask.startswith("That answer was not usable: unsupported_fact: recall 2")
    assert "does not state 9106, csk" in reask
    assert "give one recall for each fact, each quoting the line that states it" in reask, (
        "an unsupported recall's reason asks for one recall per fact (the 2026-12-07 probe)"
    )
    assert isinstance(record.proposal, Say) and record.proposal.recalls == ("[#340]", "[#284]")


def test_an_unsupported_code_after_the_reask_is_handed_back_and_never_spoken() -> None:
    """§8.3 (ii): the safety rule. Both answers state a code no line supports: `fell_back`, nothing submitted."""
    submitted: list[ActionRequest] = []
    model = _Model(MENTION_ANSWER, MENTION_ANSWER)
    record = _consult(model, submitted=submitted)
    assert (record.outcome, record.cause) == ("fell_back", "content")
    assert submitted == [] and len(model.requests) == 2 and len(record.attempts) == 2


def test_a_descriptive_fact_left_unsupported_keeps_the_words_without_the_recall() -> None:
    """§8.3 (iii): no digit; after the re-ask the words stand, the recall is recorded, not cited."""
    model = _Model(VAGUE_ANSWER, VAGUE_ANSWER)
    record = _consult(model)
    assert record.outcome == "acted" and len(model.requests) == 2
    assert isinstance(record.proposal, Say)
    assert record.proposal.words == "Your bag is safe with me." and record.proposal.recalls == ()
    assert record.proposal.quoted[0].outcome == "fact_not_said"


def test_an_act_that_says_nothing_is_done_in_one_call() -> None:
    """#881: no re-ask is spent on citations nobody hears, and the digit rule hands nothing back."""
    model = _Model(_text("nothing", "", HUNGRY, MENTION))
    record = _consult(model)
    assert record.outcome == "chose" and len(model.requests) == 1
    assert [a.failure for a in record.attempts] == [None]


def test_no_reask_when_the_ledger_would_refuse_it_or_the_cap_is_reached() -> None:
    """§4: the precheck, or `max_calls` 1, finishes the answer under §5 without a call."""
    refused = _Model(MENTION_ANSWER, RIGHT_ANSWER)
    capped = _Model(MENTION_ANSWER, RIGHT_ANSWER)
    for model, record in (
        (refused, _consult(refused, affordable=False)),
        (capped, _consult(capped, max_calls=1)),
    ):
        assert len(model.requests) == 1
        assert (record.outcome, record.cause) == ("fell_back", "content")
    vague = _Model(VAGUE_ANSWER)
    kept = _consult(vague, affordable=False)
    assert kept.outcome == "acted" and len(vague.requests) == 1


def test_one_content_reask_per_consult() -> None:
    """After an attribution re-ask no other content re-ask follows, and after a schema re-ask no attribution re-ask."""
    model = _Model(MENTION_ANSWER, "not json", RIGHT_ANSWER)
    record = _consult(model, max_calls=5)
    assert (record.outcome, record.cause) == ("fell_back", "content") and len(model.requests) == 2
    schema_first = _Model("not json", MENTION_ANSWER, RIGHT_ANSWER)
    handed = _consult(schema_first, max_calls=5)
    assert (handed.outcome, handed.cause) == ("fell_back", "content") and len(
        schema_first.requests
    ) == 2


def test_a_published_text_with_an_uncited_number_is_reasked_then_handed_back() -> None:
    """Coordinator 2026-12-06: a fill whose filler publishes the model's text (the protocol's default) is checked like
    words said. An uncited code in it is re-asked once, then the act is handed back; nothing is submitted."""
    submitted: list[ActionRequest] = []
    model = _Model(
        _notice("Locker code CSK-9106 for Vera"), _notice("Locker code CSK-9106 for Vera")
    )
    record = _consult(model, submitted=submitted, fillables=(MESSAGE,))
    assert (record.outcome, record.cause) == ("fell_back", "content")
    assert len(model.requests) == 2 and submitted == []
    assert [a.failure.reason if a.failure else None for a in record.attempts] == [
        "uncovered_value",
        "uncovered_value",
    ]

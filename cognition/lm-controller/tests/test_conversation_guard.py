"""The LM controller's side of conversation closings (pr-conversation-closings §9.2, CC-b, D-CC-9).

B1: the `end` act when the world offers `end-conversation` (G1), the rules no longer ordering a reply (G2), and a
heard line followed by how long the conversation has run, from the memory store (G3).

Expected values are literals written here by hand from the design's wording and the conversation pack's wire form
(`systems/conversation`: `end-conversation { utterance: Option<Utterance> }`), never read from the code under test.
"""

from __future__ import annotations

import json
from pathlib import Path
from typing import Any

from memory_fixtures import ALICE, BOB, CAFE, CAROL, fact, open_view, spoke
from mineworld_sdk.wire.contract import ActionRequest, Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, JsonValue

from mineworld_cognition.backend.model import Completion, Usage
from mineworld_cognition.controller.choice import (
    SOCIAL_CHOICE_SCHEMA,
    ContentFailure,
    SocialChoice,
    choice_schema,
    parse_choice,
)
from mineworld_cognition.controller.consult_inputs import with_talking
from mineworld_cognition.controller.intent import build
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Talking, Trigger, build_request
from mineworld_cognition.controller.repeats import normal
from mineworld_cognition.controller.situation import Situation
from mineworld_cognition.controller.triggers import Guard, suppression
from mineworld_cognition.controller.validate import End, validate
from mineworld_cognition.memory.home import SeatView
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.retrieve import MemorySection

NO_MEMORY = MemorySection(lines=())
TEN_O_FIVE = 10 * 3600 + 5 * 60


# ── Wire-form helpers (the conversation pack's facts and offers, by hand) ──────────────────────────────────────────


def _ref(entity: EntityId, kind: str = "person") -> dict[str, Any]:
    return {"entity": entity, "entity_type": kind}


def _person(entity: EntityId, name: str) -> dict[str, Any]:
    return {
        "id": entity,
        "entity_type": "person",
        "location": {"place": _ref(CAFE, "place"), "local": None, "facing": None},
        "tags": [],
        "components": [
            {
                "entity": entity,
                "component_type": "display-name",
                "schema_version": 1,
                "payload": {"name": name},
            }
        ],
    }


def _offer(
    action: str, target: EntityId, payload: JsonValue | None, refused: JsonValue = None
) -> dict[str, Any]:
    wire: dict[str, Any] = {
        "action_type": action,
        "target": target,
        "available": refused is None,
        "unavailable_reason": refused,
        "requirement": {
            "place": "same_place_as_actor",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        },
    }
    if payload is not None:
        wire["payload"] = payload
    return wire


def observation(*offers: dict[str, Any], at: int = TEN_O_FIVE + 600) -> Observation:
    """Alice at the café with Bob and Carol, offered `offers`."""
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": at,
            "self_location": {"place": _ref(CAFE, "place"), "local": None, "facing": None},
            "entities": [_person(ALICE, "Alice"), _person(BOB, "Bob"), _person(CAROL, "Carol")],
            "relations": [],
            "events": [],
            "affordances": list(offers),
        }
    )


TALK_BOB = _offer("talk", BOB, None)
TALK_CAROL = _offer("talk", CAROL, None)
END_BOB = _offer("end-conversation", BOB, {"utterance": None})


def started(event: int, at: int, speaker: EntityId, listener: EntityId) -> PerceivedEvent:
    return fact(
        event,
        at,
        "conversation-started",
        {"speaker": _ref(speaker), "listener": _ref(listener)},
        subjects=[speaker, listener],
        participants=[speaker, listener],
        place=CAFE,
        decision="1",
    )


def ended(event: int, at: int, speaker: EntityId, listener: EntityId, lines: int) -> PerceivedEvent:
    return fact(
        event,
        at,
        "conversation-ended",
        {
            "speaker": _ref(speaker),
            "listener": _ref(listener),
            "first_line_at": at - 60,
            "last_line_at": at - 30,
            "lines": lines,
            "how": "silence",
        },
        subjects=[speaker, listener],
        participants=[speaker, listener],
        place=CAFE,
    )


def store_with(*facts: PerceivedEvent) -> SeatView:
    store = open_view()
    ingest(store, facts, facts[-1].id)
    return store


def _completion(text: str) -> Completion:
    return Completion(
        text=text,
        finish="complete",
        usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
    )


def _choice(**fields: JsonValue) -> SocialChoice:
    base: dict[str, JsonValue] = {"act": "nothing", "to": None, "words": "", "offer": None}
    base["recalls"] = []
    base.update(fields)
    parsed = parse_choice(_completion(json.dumps(base)))
    assert isinstance(parsed, SocialChoice), parsed
    return parsed


def _situation(obs: Observation) -> Situation:
    return Situation.of(obs, NameBook.load(open_view()))


# ── G1: the end act ────────────────────────────────────────────────────────────────────────────────────────────────


def test_without_an_end_offer_the_schema_is_the_golden_and_with_one_it_gains_only_the_end_act() -> (
    None
):
    assert choice_schema(go=False, amount=False, sleep=False, end=False) is SOCIAL_CHOICE_SCHEMA
    with_end = choice_schema(go=False, amount=False, sleep=False, end=True)
    assert with_end["required"] == ["act", "to", "words", "offer", "recalls"]
    properties = with_end["properties"]
    assert isinstance(properties, dict)
    assert properties["act"] == {"type": "string", "enum": ["say", "attempt", "end", "nothing"]}
    golden = SOCIAL_CHOICE_SCHEMA["properties"]
    assert isinstance(golden, dict)
    assert {k: v for k, v in properties.items() if k != "act"} == {
        k: v for k, v in golden.items() if k != "act"
    }
    extended = choice_schema(go=True, amount=False, sleep=True, end=True)
    acts = extended["properties"]["act"]["enum"]  # type: ignore[index, call-overload]
    assert acts == ["say", "attempt", "end", "go", "sleep", "nothing"]


def test_a_request_without_an_end_offer_is_built_as_before() -> None:
    situation = _situation(observation(TALK_BOB))
    assert situation.end_with == ()
    trigger = Trigger(event=EventId("40"), kind="spoken_to", speaker=BOB, words="Hello")
    request = build_request(EntityKey("alice"), Persona(), situation, NO_MEMORY, trigger, ())
    assert request.output_schema == SOCIAL_CHOICE_SCHEMA
    system = request.messages[0].text
    assert '"end"' not in system
    assert '"act" (say, attempt or nothing)' in system
    assert (
        "When someone has just spoken to you, you may answer them or do nothing. Conversations end; you"
        " need not reply to every line." in system
    )
    assert "answer them." not in system


def test_an_end_offer_adds_the_end_act_its_rule_and_the_option_to_end() -> None:
    situation = _situation(observation(TALK_BOB, END_BOB))
    assert situation.end_with == ("Bob",)
    trigger = Trigger(event=EventId("40"), kind="spoken_to", speaker=BOB, words="Hello")
    request = build_request(EntityKey("alice"), Persona(), situation, NO_MEMORY, trigger, ())
    system = request.messages[0].text
    assert '"act" (say, attempt, end or nothing)' in system
    assert (
        'You may also use "end" with "to" set to someone you are talking with, listed under Offers as'
        ' "end-conversation with" them, to take leave of them; "words" is what you say last, or "".'
        in system
    )
    assert (
        'When someone has just spoken to you, you may answer them, end the conversation with "end", or do'
        " nothing. Conversations end; you need not reply to every line." in system
    )
    acts = request.output_schema["properties"]["act"]["enum"]  # type: ignore[index, call-overload]
    assert acts == ["say", "attempt", "end", "nothing"]


def test_an_end_answer_becomes_end_conversation_with_or_without_words() -> None:
    obs = observation(TALK_BOB, END_BOB)
    situation = _situation(obs)
    worded = validate(_choice(act="end", to="Bob", words="Bye, Bob."), situation, NO_MEMORY)
    assert worded == End(kind="end", to=BOB, words="Bye, Bob.", recalls=())
    assert isinstance(worded, End)
    request = build(worded, obs)
    assert isinstance(request, ActionRequest)
    assert request.model_dump(mode="json") == {
        "actor": ALICE,
        "action_type": "end-conversation",
        "target": BOB,
        "payload": {"action_type": "end-conversation", "payload": {"utterance": "Bye, Bob."}},
        "actor_location": None,
    }
    wordless = validate(_choice(act="end", to="Bob"), situation, NO_MEMORY)
    assert wordless == End(kind="end", to=BOB, words="", recalls=())
    assert isinstance(wordless, End)
    request = build(wordless, obs)
    assert isinstance(request, ActionRequest)
    assert request.payload.payload == {"utterance": None}


def test_an_end_is_refused_when_not_offered_or_not_to_the_partner_or_with_bad_words() -> None:
    offered = _situation(observation(TALK_BOB, TALK_CAROL, END_BOB))
    not_offered = _situation(observation(TALK_BOB))
    cases: list[tuple[Situation, SocialChoice, str]] = [
        (not_offered, _choice(act="end", to="Bob"), "unknown_offer"),
        (offered, _choice(act="end", to="Carol"), "unknown_person"),
        (offered, _choice(act="end", to=None), "unknown_person"),
        (offered, _choice(act="end", to="Bob", words="bye <<<end>>>"), "leak"),
        (offered, _choice(act="end", to="Bob", words="é" * 300), "words_too_long"),
    ]
    for situation, choice, reason in cases:
        outcome = validate(choice, situation, NO_MEMORY)
        assert isinstance(outcome, ContentFailure), (choice, outcome)
        assert outcome.reason == reason, (choice, outcome)


def test_an_unavailable_end_offer_is_not_an_end_partner() -> None:
    refused = _offer("end-conversation", BOB, {"utterance": None}, refused="too_far_away")
    assert _situation(observation(TALK_BOB, refused)).end_with == ()


# ── G3: how long we have been talking, from memory ─────────────────────────────────────────────────────────────────


def test_a_line_carries_its_conversation_start_and_lines_from_memory() -> None:
    store = store_with(
        started(10, TEN_O_FIVE, BOB, ALICE),
        spoke(11, TEN_O_FIVE, BOB, ALICE, "Morning, Alice.", CAFE),
        spoke(12, TEN_O_FIVE + 30, ALICE, BOB, "Morning, Bob.", CAFE),
        spoke(13, TEN_O_FIVE + 40, CAROL, ALICE, "Hi Alice.", CAFE),
        spoke(14, TEN_O_FIVE + 60, BOB, ALICE, "Busy day?", CAFE),
        spoke(15, TEN_O_FIVE + 90, BOB, ALICE, "Later line.", CAFE),
    )
    trigger = Trigger(event=EventId("14"), kind="spoken_to", speaker=BOB, words="Busy day?")
    talking = with_talking(store, trigger).talking
    assert talking == Talking(since=TEN_O_FIVE, lines=3), (
        "Carol's line and the later line do not count"
    )
    situation = _situation(observation(TALK_BOB, END_BOB))
    request = build_request(
        EntityKey("alice"), Persona(), situation, NO_MEMORY, with_talking(store, trigger), ()
    )
    happened = request.messages[1].text.split("WHAT JUST HAPPENED\n", 1)[1]
    assert happened == (
        "Bob said to me: <<<heard>>>Busy day?<<<end>>>\n"
        "(Bob and I have been talking since 10:05: 3 lines.)"
    )


def test_a_line_whose_conversation_start_memory_does_not_hold_counts_from_the_rebuilt_start() -> (
    None
):
    """Red team #819 N2: with the start forgotten, the start is rebuilt from the held lines (the pack's 300 s rule)."""
    store = store_with(
        spoke(10, TEN_O_FIVE - 3600, BOB, ALICE, "Earlier today.", CAFE),
        spoke(11, TEN_O_FIVE, BOB, ALICE, "Morning, Alice.", CAFE),
        spoke(12, TEN_O_FIVE + 30, BOB, ALICE, "Busy day?", CAFE),
    )
    trigger = Trigger(event=EventId("12"), kind="spoken_to", speaker=BOB, words="Busy day?")
    assert with_talking(store, trigger).talking == Talking(since=TEN_O_FIVE, lines=2)


def test_a_new_conversation_counts_from_its_own_start() -> None:
    store = store_with(
        started(10, TEN_O_FIVE, BOB, ALICE),
        spoke(11, TEN_O_FIVE, BOB, ALICE, "Morning, Alice.", CAFE),
        spoke(12, TEN_O_FIVE + 30, ALICE, BOB, "Morning, Bob.", CAFE),
        ended(13, TEN_O_FIVE + 331, BOB, ALICE, 2),
        started(14, TEN_O_FIVE + 900, BOB, ALICE),
        spoke(15, TEN_O_FIVE + 900, BOB, ALICE, "Back again.", CAFE),
    )
    trigger = Trigger(event=EventId("15"), kind="spoken_to", speaker=BOB, words="Back again.")
    assert with_talking(store, trigger).talking == Talking(since=TEN_O_FIVE + 900, lines=1)


# ── B2: the guard (G4, G5, D-CC-10) ────────────────────────────────────────────────────────────────────────────────

VECTORS = json.loads(
    (Path(__file__).parent / "fixtures" / "loop_share_vectors.json").read_text("utf-8")
)
VECTORS_SHA256 = "b565a6058ba4a9f9fc6a6c0774f8cb14804fa4a7cb2f136e67b95f8092d80a31"
"""SHA-256 of `loop_share.py` at research/experiments-2 @ 728dd16e7, the script the `measure` column was computed by."""


def test_the_guard_form_agrees_with_the_measure_except_that_it_keeps_digits() -> None:
    assert VECTORS["source_sha256"] == VECTORS_SHA256
    vectors = VECTORS["vectors"]
    assert sum(1 for v in vectors if v["digits"]) == 7 and len(vectors) == 18
    for vector in vectors:
        assert normal(vector["text"]) == vector["guard"], vector
        if vector["digits"]:
            assert vector["guard"] != vector["measure"], vector
        else:
            assert vector["guard"] == vector["measure"], vector


def conversation(
    lines: list[tuple[EntityId, str]], *, start: int = TEN_O_FIVE, first: int = 100
) -> list[PerceivedEvent]:
    """A conversation Bob starts with Alice at `start`, one line every 30 s; ids from `first`."""
    facts = [started(first, start, lines[0][0], ALICE if lines[0][0] == BOB else BOB)]
    for n, (speaker, words) in enumerate(lines):
        listener = ALICE if speaker == BOB else BOB
        facts.append(spoke(first + 1 + n, start + 30 * n, speaker, listener, words, CAFE))
    return facts


def heard(facts: list[PerceivedEvent]) -> Trigger:
    """The trigger of the last fact, a line Bob spoke to Alice."""
    line = facts[-1]
    body = line.payload.payload
    assert isinstance(body, dict)
    words = body["utterance"]
    assert isinstance(words, str)
    return Trigger(event=line.id, kind="spoken_to", speaker=BOB, words=words)


def reason_after(lines: list[tuple[EntityId, str]], consult_s: int = 0) -> str | None:
    facts = conversation(lines)
    return suppression(heard(facts), store_with(*facts), observation(TALK_BOB, END_BOB), consult_s)


A, B, C = "Thanks, Alice. I will.", "You too, Alice!", "See you tomorrow?"
OK_A, OK_B = "You're welcome, Bob.", "Enjoy the quiet start."


def test_an_alternating_loop_is_suppressed_from_the_speakers_third_line_once_four_lines_were_said() -> (
    None
):
    loop = [(BOB, A), (ALICE, OK_A), (BOB, B), (ALICE, OK_B)]
    assert reason_after([*loop, (BOB, A)]) == "repeat", "A, B, A: the third line repeats the first"
    assert reason_after([*loop, (BOB, A), (ALICE, OK_A), (BOB, B)]) == "repeat"
    assert reason_after([*loop, (BOB, "Thanks,  alice!  I WILL...")]) == "repeat", "normal form"


def test_a_new_line_resets_and_a_short_conversation_never_suppresses() -> None:
    loop = [(BOB, A), (ALICE, OK_A), (BOB, B), (ALICE, OK_B)]
    assert reason_after([*loop, (BOB, C)]) is None
    assert reason_after([(BOB, A), (ALICE, OK_A), (BOB, A)]) is None, "2 lines before it"
    assert reason_after([(BOB, A), (BOB, A), (BOB, A), (BOB, A)]) is None, "3 lines before it"
    assert reason_after([(BOB, A), (BOB, A), (BOB, A), (BOB, A), (BOB, A)]) == "repeat", (
        "4 before it"
    )


def test_a_counteroffer_that_differs_only_in_a_number_is_never_a_repeat() -> None:
    loop = [(BOB, "I'll pay 7"), (ALICE, "No."), (BOB, "I'll pay 6"), (ALICE, "No.")]
    assert reason_after([*loop, (BOB, "I'll pay 5")]) is None
    assert reason_after([*loop, (BOB, "I'll pay 7")]) == "repeat", "the same number is a repeat"


def test_a_greeting_repeated_in_a_new_conversation_is_answered() -> None:
    hello = "Hello, Alice."
    first = conversation([(BOB, hello), (ALICE, "Hi Bob."), (BOB, B), (ALICE, OK_B)])
    gone = ended(110, TEN_O_FIVE + 421, BOB, ALICE, 4)
    second = conversation([(BOB, hello)], start=TEN_O_FIVE + 3600, first=120)
    facts = [*first, gone, *second]
    store = store_with(*facts)
    assert suppression(heard(facts), store, observation(TALK_BOB, END_BOB), 0) is None


def test_a_line_memory_holds_cut_is_never_a_repeat() -> None:
    long = "x" * 99 + " the rest differs"
    loop = [(BOB, long), (ALICE, OK_A), (BOB, B), (ALICE, OK_B)]
    assert reason_after([*loop, (BOB, "x" * 99 + " and here it is other")]) is None


def test_a_line_from_someone_the_world_parted_me_from_is_closed_but_out_of_reach_is_not() -> None:
    facts = conversation([(BOB, "Bye, Alice.")])
    store = store_with(*facts)
    parted = _offer(
        "talk", BOB, None, refused={"system": {"code": "conversation-closed", "detail": "x"}}
    )
    assert suppression(heard(facts), store, observation(parted), 0) == "closed"
    far = _offer("talk", BOB, None, refused="too_far_away")
    assert suppression(heard(facts), store, observation(far), 0) is None
    other = _offer(
        "talk", BOB, None, refused={"system": {"code": "malformed-payload", "detail": "x"}}
    )
    assert suppression(heard(facts), store, observation(other), 0) is None


def test_the_budget_counts_from_the_conversations_start_not_from_the_first_consult() -> None:
    guard = Guard(consult_s=11 * 60)
    start = TEN_O_FIVE
    facts = [
        started(200, start, ALICE, BOB),
        spoke(201, start, ALICE, BOB, "Morning, Bob.", CAFE),
        spoke(202, start + 240, BOB, ALICE, "Morning.", CAFE),
        spoke(203, start + 480, ALICE, BOB, "Coffee?", CAFE),
        spoke(204, start + 659, BOB, ALICE, "How was it?", CAFE),
        spoke(205, start + 661, BOB, ALICE, "Anything new?", CAFE),
    ]
    store = store_with(*facts)
    obs = observation(TALK_BOB, END_BOB)
    admitted = [guard.admits(heard(facts[: n + 1]), store, obs) for n in (2, 4, 5)]
    assert admitted == [True, True, False], "10 min 59 s consulted; 11 min 1 s not"
    assert guard.counts() == {
        "suppressed_closed": 0,
        "suppressed_repeat": 0,
        "suppressed_budget": 1,
    }
    again = [
        *facts,
        ended(206, start + 962, ALICE, BOB, 5),
        *conversation([(BOB, "Back.")], start=start + 3600, first=210),
    ]
    assert guard.admits(heard(again), store_with(*again), obs), (
        "a new conversation has a fresh budget"
    )
    unbudgeted = Guard(consult_s=0)
    assert unbudgeted.admits(heard(facts), store, obs), "0 is no budget"


def test_only_lines_spoken_to_me_are_ever_suppressed() -> None:
    facts = conversation([(BOB, A)] * 6)
    store = store_with(*facts)
    parted = _offer(
        "talk", BOB, None, refused={"system": {"code": "conversation-closed", "detail": "x"}}
    )
    arrived = Trigger(event=facts[-1].id, kind="arrived", speaker=BOB, words="")
    assert suppression(arrived, store, observation(parted), 1) is None


def test_a_loop_whose_start_memory_no_longer_holds_is_still_a_repeat() -> None:
    """D-b7: the day's retention pass keeps a conversation's lines but not its start; a loop running across it is
    judged on the pair's held lines."""
    lines = [(BOB, A), (ALICE, OK_A), (BOB, B), (ALICE, OK_B), (BOB, A)]
    facts = conversation(lines)[1:]  # the start is not held
    store = store_with(*facts)
    obs = observation(TALK_BOB, END_BOB)
    assert suppression(heard(facts), store, obs, 11 * 60) == "repeat"
    short = conversation([(BOB, A), (ALICE, OK_A), (BOB, A)])[1:]
    assert suppression(heard(short), store_with(*short), obs, 11 * 60) is None, "3 held lines"


MIDNIGHT = 86_400


def test_a_fresh_conversation_after_the_days_pass_is_not_counted_with_the_days_older_ones() -> None:
    """Red team #819 (D-b7 flaw): the day's pass dropped every start and end. Bob and Alice talked at 20:00; at 23:59
    Alice greets Bob again and at 00:01 he answers with a line he said at 20:00. It is line 2 of a fresh conversation
    (the 20:00 lines are hours older than the pack's 300 s gap), so it is consulted, and G3 and the budget count
    from 23:59, not from 20:00."""
    evening = MIDNIGHT - 4 * 3600
    facts = [
        spoke(300, evening, BOB, ALICE, "Hi Alice.", CAFE),
        spoke(301, evening + 30, ALICE, BOB, "Hi.", CAFE),
        spoke(302, evening + 60, BOB, ALICE, "How are you?", CAFE),
        spoke(303, evening + 90, ALICE, BOB, "Fine.", CAFE),
        spoke(304, MIDNIGHT - 60, ALICE, BOB, "Bob!", CAFE),
        spoke(305, MIDNIGHT + 60, BOB, ALICE, "Hi Alice.", CAFE),
    ]
    store = store_with(*facts)
    obs = observation(TALK_BOB, END_BOB)
    assert suppression(heard(facts), store, obs, 0) is None
    talking = with_talking(store, heard(facts)).talking
    assert talking == Talking(since=MIDNIGHT - 60, lines=2)
    assert suppression(heard(facts), store, obs, 11 * 60) is None, "2 minutes into it, not 4 hours"
    late = [
        *facts,
        spoke(306, MIDNIGHT + 300, ALICE, BOB, "Good.", CAFE),
        spoke(307, MIDNIGHT + 540, ALICE, BOB, "And you?", CAFE),
        spoke(308, MIDNIGHT - 60 + 11 * 60, BOB, ALICE, "Still here.", CAFE),
    ]
    assert suppression(heard(late), store_with(*late), obs, 11 * 60) == "budget", (
        "11 min since 23:59"
    )

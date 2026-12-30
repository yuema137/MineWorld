"""A reply waits for the line it answers to end (`pr-cc-d-speaking-time.md` §4.4 "LM seats", §5 c4; ARC-393).

```text
hosted, scale 12   a decided reply to Bob, who is still speaking until 20, is sent only once an observation's `at`
                   reaches 20: never on the fake wall clock (M-5); the prompt says "Bob is still speaking"
hosted, order      the reply is built from the observation that released it, whichever task sees that one first
hosted, ended      the conversation ends while the reply is held: it is dropped, never sent (#821)
lockstep           a line still in flight at a step is consulted at the first step whose `at` reaches its end;
                   one whose conversation ended meanwhile is dropped unconsulted
lockstep, my own    a line that ended while I say one myself is consulted when mine has ended, once, also after a
                   restart (#1189); if we parted or its speaker turned to somebody else meanwhile, there is no call
moved on           an accepted `walk-to` or `sleep` after the line makes what is held for it stale (#825)
schema 1           a `spoke` without `until` holds nothing, as before CC-d
```

The hosted cases run the real `SeatRunner` against the scripted connector (`scripted_seat.py`), with a fake wall
clock whose sleeps return at once: a hold on wall time would send the reply long before the world reaches `until`.
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import open_view
from mineworld_sdk.resuming import ResumingSeat, Seen
from mineworld_sdk.wire.contract import ActionRecord, ActionRequest, Observation, PerceivedEvent
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, EntityKey, EventId
from scripted_seat import (
    INVITE,
    OBSERVER,
    PLACE,
    FakeClock,
    Link,
    ScriptedServer,
    perceived,
    spoke,
    until,
    welcome,
)
from support import completion, run
from test_lockstep_seat import hello, serve

from mineworld_cognition.backend.model import Completion, CompletionRequest, ModelBackend
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import CognitionConfig, default_acts_after_words
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.hold import MovedOn, stale, waits
from mineworld_cognition.controller.homes import SeatHomes
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.scheduled import ScheduledAct
from mineworld_cognition.controller.seat import SeatRunner
from mineworld_cognition.controller.triggers import detect
from mineworld_cognition.gateway import Budget, ModelGateway, Router
from mineworld_cognition.memory.config import MemoryConfig

ALICE = EntityKey("alice")
BOB = "5"
LINE_ENDS = 20
SAY_TO_BOB = json.dumps(
    {"act": "say", "to": "Bob", "words": "Good morning, Bob.", "offer": None, "recalls": []}
)
NOTHING = json.dumps({"act": "nothing", "to": None, "words": "", "offer": None, "recalls": []})


class _Wall:
    def now(self) -> int:
        return 1_700_000_000


class _Answers:
    def __init__(self, text: str) -> None:
        self.text = text
        self.requests: list[CompletionRequest] = []

    async def complete(self, request: CompletionRequest) -> Completion:
        self.requests.append(request)
        return completion(self.text)

    async def aclose(self) -> None:
        return None


def _welcome_at_scale(scale: int) -> str:
    frame = json.loads(welcome(resume=1))
    frame["world"]["time_scale"] = scale
    return json.dumps(frame)


def _bob(speaking_until: int | None) -> dict[str, Any]:
    components: list[dict[str, Any]] = [
        {
            "entity": BOB,
            "component_type": "display-name",
            "schema_version": 1,
            "payload": {"name": "Bob"},
        }
    ]
    if speaking_until is not None:
        components.append(
            {
                "entity": BOB,
                "component_type": "speaking",
                "schema_version": 1,
                "payload": {"until": speaking_until},
            }
        )
    return {
        "id": BOB,
        "entity_type": "person",
        "location": {
            "place": {"entity": PLACE, "entity_type": "place"},
            "local": None,
            "facing": None,
        },
        "tags": [],
        "components": components,
    }


def _talk_to_bob(available: bool) -> dict[str, Any]:
    return {
        "action_type": "talk",
        "target": BOB,
        "available": available,
        "unavailable_reason": None if available else "busy",
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        },
    }


def _me(speaking_until: int) -> dict[str, Any]:
    speaking: dict[str, Any] = _bob(speaking_until)["components"][1]
    return _bob(None) | {"id": OBSERVER, "components": [speaking | {"entity": OBSERVER}]}


def _observation(
    at: int, *, speaking_until: int | None, i_speak_until: int | None = None
) -> dict[str, Any]:
    """Bob in my place; while he or I speak, conversation discloses `speaking` and refuses my `talk` to him `busy`."""
    return {
        "observer": OBSERVER,
        "at": at,
        "self_location": {
            "place": {"entity": PLACE, "entity_type": "place"},
            "local": None,
            "facing": None,
        },
        "entities": [
            _bob(speaking_until),
            *([] if i_speak_until is None else [_me(i_speak_until)]),
        ],
        "relations": [],
        "events": [],
        "affordances": [_talk_to_bob(speaking_until is None and i_speak_until is None)],
    }


def _frame(seq: int, at: int, *, speaking_until: int | None) -> str:
    return json.dumps(
        {
            "t": "observation",
            "seq": seq,
            "revision": 1,
            "acted_through": None,
            "observation": _observation(at, speaking_until=speaking_until),
        }
    )


def _line(event: str, *, at: int, ends: int | None) -> dict[str, Any]:
    """Bob's `spoke` to me: schema 2 with `until` (CC-d §4.2), or schema 1 without it when `ends` is `None`."""
    fact = spoke(event, speaker=BOB, utterance="Morning! Lovely weather today, isn't it?", at=at)
    if ends is not None:
        fact["payload"]["schema_version"] = 2
        fact["payload"]["payload"]["until"] = ends
    return fact


def _ended(event: str, at: int) -> dict[str, Any]:
    reference = {"entity": PLACE, "entity_type": "place"}
    people = {"speaker": {"entity": BOB, "entity_type": "person"}}
    return {
        "id": event,
        "at": at,
        "event_type": "conversation-ended",
        "subjects": [BOB, OBSERVER],
        "participants": [BOB, OBSERVER],
        "place": reference,
        "caused_by": {"action": "42"},
        "payload": {
            "event_type": "conversation-ended",
            "schema_version": 2,
            "payload": {
                **people,
                "listener": {"entity": OBSERVER, "entity_type": "person"},
                "first_line_at": at - 10,
                "last_line_at": at - 1,
                "lines": 2,
                "how": "farewell",
            },
        },
        "visibility": {"place": reference},
        "provenance": {"emitted_by": "conversation", "controller_decision": "42"},
    }


def _runner(
    tmp_path: Path,
    server: ScriptedServer,
    backend: ModelBackend,
    clock: FakeClock,
    breaker: dict[str, Any] | None = None,
    scheduled: tuple[ScheduledAct, ...] = (),
    **controller: object,
) -> SeatRunner:
    config = CognitionConfig.model_validate(
        {
            "recording": {"mode": "scripted"},
            "tiers": {"social": "local"},
            "backends": {
                "local": {
                    "kind": "openai-compatible",
                    "base_url": "http://127.0.0.1:11434/v1",
                    "model": "fake-model",
                    "structured_output": "none",
                }
            },
            "controller": {"handback_s": 10, "consult_deadline_s": 20} | controller,
            **({} if breaker is None else {"breaker": breaker}),
        }
    )
    budget = Budget.of(BudgetPolicy(), MemoryLedger(), _Wall())
    return SeatRunner(
        config,
        LmSeat(key=ALICE, memory=None, scheduled=scheduled),
        router=Router({"social": ModelGateway(backend, budget)}, budget),
        connector=server,
        invite=Invite(INVITE),
        nickname="cognition",
        store_dir=tmp_path / "store",
        homes=SeatHomes(tmp_path / "store", MemoryConfig()),
        clock=clock.time,
        sleep=clock.sleep,
    )


def _submits(link: Link) -> list[dict[str, Any]]:
    return [frame for frame in link.sent if frame["t"] == "submit"]


def _counters(tmp_path: Path) -> dict[str, Any]:
    path = tmp_path / "store" / "alice.decisions.jsonl"
    lines = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]
    return [line for line in lines if line.get("kind") == "counters"][-1]


async def _settle(rounds: int = 300) -> None:
    for _ in range(rounds):
        await asyncio.sleep(0)


async def _stop(task: asyncio.Task[None]) -> None:
    task.cancel()
    await asyncio.gather(task, return_exceptions=True)


def test_at_scale_12_a_reply_is_held_until_an_observation_reaches_the_lines_end(
    tmp_path: Path,
) -> None:
    # M-5: a hold on the wall clock (here a fake one, whose sleeps return at once, at 12 world seconds per wall
    # second) sends the reply before any observation reaches 20, and the world would refuse it `busy`.
    clock = FakeClock()
    backend = _Answers(SAY_TO_BOB)

    async def scenario() -> tuple[int, int, list[dict[str, Any]]]:
        link = Link(_welcome_at_scale(12), _frame(1, 4, speaking_until=LINE_ENDS))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link), backend, clock).run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", _line("2", at=4, ends=LINE_ENDS)))
        await until(lambda: len(backend.requests) == 1, "the consult on Bob's line")
        await _settle()
        before = len(_submits(link))
        link.say(_frame(2, 12, speaking_until=LINE_ENDS))
        await _settle()
        during = len(_submits(link))
        link.say(_frame(3, LINE_ENDS, speaking_until=None))
        await until(lambda: len(_submits(link)) == 1, "the reply, once the line has ended")
        (submit,) = _submits(link)
        link.say(
            json.dumps(
                {
                    "t": "result",
                    "token": submit["token"],
                    "action_id": "7",
                    "result": {"accepted": {"events": ["8"]}},
                }
            )
        )
        await until(
            lambda: (
                (tmp_path / "store" / "alice.decisions.jsonl").exists()
                and bool(read_decisions(tmp_path / "store" / "alice.decisions.jsonl"))
            ),
            "the logged decision",
        )
        await _stop(task)
        return before, during, _submits(link)

    before, during, submits = run(scenario())
    assert (before, during) == (0, 0), "nothing is said while Bob still holds the floor"
    assert [frame["request"]["action_type"] for frame in submits] == ["talk"]
    assert submits[0]["request"]["payload"]["payload"] == {"utterance": "Good morning, Bob."}
    (record,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert record.record.outcome == "acted"
    assert record.input.trigger.until == LINE_ENDS
    prompt = backend.requests[0].messages[1].text
    assert "Bob is still speaking (until 00:00:20)." in prompt
    assert "When that line ends I can talk to: Bob" in prompt
    # Issue #874: the rules let the model choose him from the list he stands on, and never tell it to stay silent.
    rules = backend.requests[0].messages[0].text
    both = '"I can talk to" or "When that line ends I can talk to"'
    assert f'"to" (a name copied exactly from {both}, or null)' in rules
    assert (
        f'speak to someone listed under {both}; when neither names anybody, choose "nothing".'
        in rules
    )
    assert "when it says nobody" not in rules
    assert _counters(tmp_path)["held_replies"] == 1


def watch_wakes_last(monkeypatch: pytest.MonkeyPatch) -> list[int]:
    """The hold and the seat's own watch wait for the same observation, and the event loop may wake either first. From
    here on the watch always comes last. Returns the observations it came late to, as they come."""
    changed = ResumingSeat.changed
    delayed: list[int] = []

    async def watch_last(self: ResumingSeat, after: Seen | None = None) -> Seen:
        seen = await changed(self, after)
        task = asyncio.current_task()
        if task is not None and getattr(task.get_coro(), "__name__", "") == "_watch":
            delayed.append(seen.frame.seq)
            await _settle(20)
        return seen

    monkeypatch.setattr(ResumingSeat, "changed", watch_last)
    return delayed


def test_a_held_reply_is_built_from_the_observation_that_released_it(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # Built from the watch's older observation, the reply finds `talk` still `busy`, and nobody says anything.
    delayed = watch_wakes_last(monkeypatch)
    backend = _Answers(SAY_TO_BOB)

    async def scenario() -> int:
        link = Link(_welcome_at_scale(12), _frame(1, 4, speaking_until=LINE_ENDS))
        server = ScriptedServer(link)
        task = asyncio.create_task(_runner(tmp_path, server, backend, FakeClock()).run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", _line("2", at=4, ends=LINE_ENDS)))
        await until(lambda: len(backend.requests) == 1, "the consult on Bob's line")
        await _settle()
        link.say(_frame(2, LINE_ENDS, speaking_until=None))
        await _settle()
        await _stop(task)
        return len(_submits(link))

    said = run(scenario())
    assert delayed == [1, 2], "the watch was found by its name and came late to both observations"
    assert said == 1


def test_a_held_reply_is_dropped_when_the_conversation_ends_before_the_line_does(
    tmp_path: Path,
) -> None:
    clock = FakeClock()
    backend = _Answers(SAY_TO_BOB)

    async def scenario() -> list[dict[str, Any]]:
        link = Link(_welcome_at_scale(12), _frame(1, 4, speaking_until=LINE_ENDS))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link), backend, clock).run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", _line("2", at=4, ends=LINE_ENDS)))
        await until(lambda: len(backend.requests) == 1, "the consult on Bob's line")
        link.say(perceived("3", _ended("3", 10)))
        await _settle()
        link.say(_frame(2, LINE_ENDS, speaking_until=None))
        await until(
            lambda: (
                (tmp_path / "store" / "alice.decisions.jsonl").exists()
                and bool(read_decisions(tmp_path / "store" / "alice.decisions.jsonl"))
            ),
            "the logged decision",
        )
        await _settle()
        await _stop(task)
        return _submits(link)

    assert run(scenario()) == []
    (record,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert (record.record.outcome, record.record.cause) == ("dropped", "stale-hold")
    counters = _counters(tmp_path)
    assert (counters["held_replies"], counters["dropped_held"]) == (1, 1)


def _lockstep_step(
    at: int,
    *facts: dict[str, Any],
    speaking_until: int | None = None,
    i_speak_until: int | None = None,
) -> dict[str, Any]:
    return {
        "t": "step",
        "seat": "alice",
        "at": at,
        "observation": _observation(at, speaking_until=speaking_until, i_speak_until=i_speak_until),
        "perceived": list(facts),
        "through": facts[-1]["id"] if facts else None,
    }


def test_lockstep_consults_a_line_at_the_first_step_that_reaches_its_end(tmp_path: Path) -> None:
    # The step at 30 hears Bob's line, which ends at 45: no consult there. The step at 60 consults and replies.
    frames = [
        hello(),
        _lockstep_step(30, _line("2", at=30, ends=45), speaking_until=45),
        _lockstep_step(60, speaking_until=None),
        {"t": "bye"},
    ]
    backend = _Answers(SAY_TO_BOB)
    status, fake = serve(tmp_path, frames, backend, accept=True)
    assert status == 0
    kinds = [frame["t"] for frame in fake.received]
    assert kinds == ["ready", "done", "submit", "done"]
    (record,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert record.input.observation.at == 60
    assert record.record.outcome == "acted"
    assert "is still speaking" not in backend.requests[0].messages[1].text
    # Nobody on the second list: the rules read as they always did, so recorded requests still replay.
    rules = backend.requests[0].messages[0].text
    assert (
        'Use "say" only to speak to someone listed under "I can talk to"; when it says nobody, choose "nothing".'
        in rules
    )
    assert "When that line ends" not in rules
    assert _counters(tmp_path)["held_replies"] == 1


def test_lockstep_drops_a_held_line_whose_conversation_ended_before_it_was_consulted(
    tmp_path: Path,
) -> None:
    frames = [
        hello(),
        _lockstep_step(30, _line("2", at=30, ends=45), speaking_until=45),
        _lockstep_step(40, _ended("3", 40), speaking_until=45),
        _lockstep_step(60, speaking_until=None),
        {"t": "bye"},
    ]
    backend = _Answers(SAY_TO_BOB)
    status, fake = serve(tmp_path, frames, backend, accept=True)
    assert status == 0
    assert [frame["t"] for frame in fake.received] == ["ready", "done", "done", "done"]
    assert backend.requests == []
    assert not (tmp_path / "store" / "alice.decisions.jsonl").exists() or not read_decisions(
        tmp_path / "store" / "alice.decisions.jsonl"
    )
    counters = _counters(tmp_path)
    assert (counters["held_replies"], counters["dropped_held"]) == (1, 1)


BOB_SPOKE = [
    _lockstep_step(30, _line("2", at=30, ends=35), speaking_until=35, i_speak_until=45),
    _lockstep_step(36, i_speak_until=45),
]
"""Bob says a line to me while I say one to somebody else, and ends before I do."""


def _after_bob_spoke(
    tmp_path: Path, backend: ModelBackend, restarted: bool, *steps: dict[str, Any]
) -> None:
    """Serves `BOB_SPOKE` and then `steps`, in one process or with a stop and a new one between them."""
    again = [{"t": "bye"}, hello() | {"since": {"alice": "2"}}] if restarted else []
    frames = [hello(), *BOB_SPOKE, *again, *steps, {"t": "bye"}]
    first = frames.index({"t": "bye"}) + 1
    for life in (frames[:first], frames[first:]):
        if life:
            assert serve(tmp_path, life, backend, accept=True)[0] == 0


@pytest.mark.parametrize("restarted", [False, True])
def test_lockstep_consults_a_line_heard_while_i_speak_when_my_own_has_ended(
    tmp_path: Path, restarted: bool
) -> None:
    backend = _Answers(SAY_TO_BOB)
    _after_bob_spoke(tmp_path, backend, restarted, _lockstep_step(45), _lockstep_step(57))
    (record,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert (record.input.observation.at, record.record.outcome) == (45, "acted")
    assert len(backend.requests) == 1, "asked once, and the answer was not refused"


@pytest.mark.parametrize("restarted", [False, True])
@pytest.mark.parametrize("why", ["ended", "superseded"])
def test_lockstep_makes_no_call_for_a_line_that_waited_for_mine_and_is_not_open_any_more(
    tmp_path: Path, why: str, restarted: bool
) -> None:
    turned = spoke("3", speaker=BOB, listener="7", at=40)
    since = _ended("3", 40) if why == "ended" else turned
    backend = _Answers(SAY_TO_BOB)
    _after_bob_spoke(tmp_path, backend, restarted, _lockstep_step(45, since))
    assert backend.requests == []
    log = (tmp_path / "store" / "alice.decisions.jsonl").read_text(encoding="utf-8")
    rows = [json.loads(line) for line in log.splitlines()]
    assert [row["reason"] for row in rows if row["kind"] == "unasked"] == [why]


def test_what_is_not_a_line_to_me_does_not_wait_for_mine() -> None:
    seen = Observation.model_validate(_observation(40, speaking_until=None, i_speak_until=45))
    felt = Trigger(event=EventId("2"), kind="feeling", speaker=None, words="I am hungry.")
    assert not waits(felt, seen)


def test_a_schema_one_line_holds_nothing(tmp_path: Path) -> None:
    # Old cassettes and the suite's own fixtures carry `spoke` schema 1, without `until`: consulted at once.
    frames = [
        hello(),
        _lockstep_step(30, _line("2", at=30, ends=None), speaking_until=None),
        {"t": "bye"},
    ]
    backend = _Answers(NOTHING)
    status, _fake = serve(tmp_path, frames, backend)
    assert status == 0
    (record,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert record.input.observation.at == 30
    assert record.input.trigger.until is None
    assert "until" not in record.input.trigger.model_dump(mode="json")


def _walk_to() -> ActionRequest:
    walk = ActionTypeId("walk-to")
    return ActionRequest(
        actor=EntityId(OBSERVER),
        action_type=walk,
        target=None,
        payload=ActionRecord(action_type=walk, payload={}),
    )


def test_setting_out_after_the_line_makes_what_is_held_for_it_stale_and_before_it_does_not() -> (
    None
):
    line = PerceivedEvent.model_validate(_line("4", at=30, ends=45))
    store = open_view()
    (trigger,) = detect((line,), EntityId(OBSERVER), store, None, 30, {}, 0)
    assert isinstance(trigger, Trigger) and trigger.until == 45
    observation = Observation.model_validate(_observation(40, speaking_until=45))

    before = MovedOn(default_acts_after_words())
    before.acted(_walk_to(), accepted=True, cursor=EventId("3"))
    assert stale(trigger.event, EntityId(BOB), store, observation, before) is None

    refused = MovedOn(default_acts_after_words())
    refused.acted(_walk_to(), accepted=False, cursor=EventId("4"))
    assert stale(trigger.event, EntityId(BOB), store, observation, refused) is None

    after = MovedOn(default_acts_after_words())
    after.acted(_walk_to(), accepted=True, cursor=EventId("4"))
    assert stale(trigger.event, EntityId(BOB), store, observation, after) == "moved-on"

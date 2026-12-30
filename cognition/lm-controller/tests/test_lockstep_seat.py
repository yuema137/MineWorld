"""The lockstep seat over a frame pipe (MA-3b C-b4; §4.4): a scripted run plays `mineworld run --cognition`'s side.

```text
exchange     hello → ready with the home's cursor; a spoken line is a consult; bye ends the process with 0
handback     a consult refused by a world-day ceiling is `done{handback: true}`; one that chose is not
no deadline  a model slower than `consult_deadline_s` is still acted on: lockstep measures no deadline
fatal        a model that stays unavailable, a frame out of turn, a wrong version, a seat the decision JSON
             does not assign to lm: a `fatal` frame, status 1, never a fallback
replay       an invalid answer is recorded, and its replay reproduces the same layered fallback
summaries    the `summarize` gateway an assisted retention policy uses shares the retry-then-stop rule
```
"""

from __future__ import annotations

import asyncio
import json
from collections import deque
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.ids import EntityId, EntityKey
from scripted_seat import OBSERVER, PLACE, spoke
from support import completion, request, run

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    ModelBackend,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import CognitionConfig, build_router
from mineworld_cognition.controller import lockstep_host
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.scheduled import ScheduledAct
from mineworld_cognition.gateway import Budget, Lockstep, ModelGateway, ModelUnavailable
from mineworld_cognition.record import Cassette, RecordingBackend, ReplayBackend
from mineworld_cognition.summary_boundary import SummaryBoundaryGateway

INSTANCE = "1a2b3c4d5e6f70819293a4b5c6d7e8f9"
NOTHING = json.dumps({"act": "nothing", "to": None, "words": "", "offer": None, "recalls": []})


class FakeRun:
    """`mineworld run`'s side of the pipe: frames to send, frames received, and a reply to each `submit`."""

    def __init__(
        self, frames: list[dict[str, Any]], *, accept: bool = False, leads_to: tuple[str, ...] = ()
    ) -> None:
        self._to_send: deque[str] = deque(json.dumps(frame) for frame in frames)
        self.received: list[dict[str, Any]] = []
        self._result: object = {"accepted": {"events": list(leads_to)}} if accept else "unavailable"

    async def read(self) -> str | None:
        await asyncio.sleep(0)
        return self._to_send.popleft() if self._to_send else None

    def write(self, line: str) -> None:
        frame: dict[str, Any] = json.loads(line)
        self.received.append(frame)
        if frame["t"] == "submit":
            self._to_send.appendleft(
                json.dumps(
                    {
                        "t": "answer",
                        "seat": frame["seat"],
                        "result": {"t": "result", "action_id": "9", "result": self._result},
                        "perceived": [],
                        "through": None,
                    }
                )
            )

    def kinds(self) -> list[str]:
        return [frame["t"] for frame in self.received]


def hello(version: int = 2, seat: str = "alice") -> dict[str, Any]:
    return {
        "t": "hello",
        "version": version,
        "world_instance": INSTANCE,
        "step": 30,
        "seats": [{"seat": seat, "entity": OBSERVER}],
        "since": {seat: None},
    }


def observation(at: int) -> dict[str, Any]:
    return {
        "observer": OBSERVER,
        "at": at,
        "self_location": {
            "place": {"entity": PLACE, "entity_type": "place"},
            "local": None,
            "facing": None,
        },
        "entities": [],
        "relations": [],
        "events": [],
        "affordances": [],
    }


def step(at: int, *facts: dict[str, Any]) -> dict[str, Any]:
    through = facts[-1]["id"] if facts else None
    return {
        "t": "step",
        "seat": "alice",
        "at": at,
        "observation": observation(at),
        "perceived": list(facts),
        "through": through,
    }


def lines_to_alice(*at_ids: tuple[int, str]) -> list[dict[str, Any]]:
    """One step per line said to Alice by person 5, each at its own instant."""
    return [step(at, spoke(event, speaker="5", at=at)) for at, event in at_ids]


def config(
    tmp_path: Path,
    *,
    budgets: dict[str, int] | None = None,
    controller: dict[str, object] | None = None,
    retry: dict[str, object] | None = None,
) -> CognitionConfig:
    decisions = tmp_path / "seats.json"
    decisions.write_text(
        json.dumps(
            {
                "format": 4,
                "world": "test",
                "digest": "0",
                "seats": [
                    {
                        "seat": "alice",
                        "model": {"id": "rule", "assigned": "lm", "chain": ["lm", "rule"]},
                        "memory": None,
                        "scheduled": [],
                    }
                ],
            }
        ),
        encoding="utf-8",
    )
    return CognitionConfig.model_validate(
        {
            "recording": {"mode": "scripted"},
            "tiers": {"social": "local"},
            "backends": {
                "local": {
                    "kind": "openai-compatible",
                    "base_url": "http://127.0.0.1:9/v1",
                    "model": "fake-model",
                    "structured_output": "none",
                }
            },
            "budgets": budgets or {},
            "controller": {"consult_deadline_s": 1, **(controller or {})},
            "retry": retry or {},
            "store": str(tmp_path / "store"),
            "decisions_json": str(decisions),
            "lockstep_attempts": 2,
        }
    )


def serve(
    tmp_path: Path,
    frames: list[dict[str, Any]],
    backend: ModelBackend,
    *,
    budgets: dict[str, int] | None = None,
    accept: bool = False,
    leads_to: tuple[str, ...] = (),
    controller: dict[str, object] | None = None,
    retry: dict[str, object] | None = None,
    scheduled: tuple[ScheduledAct, ...] = (),
) -> tuple[int, FakeRun]:
    chosen = config(tmp_path, budgets=budgets, controller=controller, retry=retry)
    router = build_router(chosen, scripted=backend, lockstep=Lockstep(attempts=2, sleep=_no_wait))
    fake = FakeRun(frames, accept=accept, leads_to=leads_to)

    async def serving() -> int:
        try:
            return await lockstep_host.serve(
                chosen,
                [LmSeat(key=EntityKey("alice"), memory=None, scheduled=scheduled)],
                router=router,
                store_dir=tmp_path / "store",
                channel=fake,
            )
        finally:
            await router.aclose()

    return run(serving(), timeout_s=30), fake


async def _no_wait(_seconds: float) -> None:
    return None


def answering(text: str) -> Callable[[CompletionRequest], Completion]:
    return lambda _: completion(text)


def test_hello_is_ready_with_the_homes_cursor_a_line_is_a_consult_and_bye_exits_zero(
    tmp_path: Path,
) -> None:
    backend = ScriptedBackend(answering(NOTHING))
    frames = [hello(), *lines_to_alice((100, "2"), (130, "4")), {"t": "bye"}]
    status, fake = serve(tmp_path, frames, backend)
    assert status == 0
    assert fake.kinds() == ["ready", "done", "done"]
    assert fake.received[0] == {"t": "ready", "version": 2, "cursors": {"alice": None}}
    assert [frame["handback"] for frame in fake.received[1:]] == [None, None]
    decisions = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert [d.input.trigger.kind for d in decisions] == ["spoken_to", "spoken_to"]
    assert backend.calls == 2
    # A second process resumes the home: `ready` names the cursor the first left.
    status, fake = serve(tmp_path, [hello(), {"t": "bye"}], backend)
    assert fake.received[0]["cursors"] == {"alice": "4"}


def test_a_world_day_refusal_hands_back_and_a_choice_does_not(tmp_path: Path) -> None:
    backend = ScriptedBackend(answering(NOTHING))
    frames = [hello(), *lines_to_alice((100, "2"), (130, "4"), (86_500, "6")), {"t": "bye"}]
    status, fake = serve(tmp_path, frames, backend, budgets={"calls_per_world_day": 1})
    assert status == 0
    # The refusal names its class and the decision record that refused (MC-0): consult 2 of this seat.
    assert [frame["handback"] for frame in fake.received[1:]] == [
        None,
        {"cause": "budget", "consult": 2},
        None,
    ]
    decisions = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert [d.record.outcome for d in decisions] == ["chose", "budget", "chose"]


def test_no_consult_deadline_is_applied(tmp_path: Path) -> None:
    # consult_deadline_s is 1; the model takes 1.5 s; hosted, the consult would fall back on `deadline`.
    backend = ScriptedBackend(answering(NOTHING), delay_s=1.5)
    status, fake = serve(tmp_path, [hello(), *lines_to_alice((100, "2")), {"t": "bye"}], backend)
    assert status == 0
    (decision,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert decision.record.outcome == "chose"
    assert fake.received[1]["handback"] is None


def test_a_model_that_stays_unavailable_is_fatal_not_a_fallback(tmp_path: Path) -> None:
    backend = ScriptedBackend(lambda _: BackendFailure(reason="timeout"))
    status, fake = serve(tmp_path, [hello(), *lines_to_alice((100, "2"))], backend)
    assert status == 1
    assert fake.kinds() == ["ready", "fatal"]
    assert "ModelUnavailable" in fake.received[-1]["reason"]
    assert fake.received[-1]["seat"] == "alice"
    assert backend.calls == 2, "lockstep_attempts"


@pytest.mark.parametrize(
    ("frames", "named"),
    [
        ([hello(version=1)], "lockstep version 1"),
        ([hello(seat="bob")], "does not assign to lm"),
        ([hello(), {"t": "bye", "extra": 1}], "not a lockstep frame"),
        (
            [hello(), {"t": "hello", **{k: v for k, v in hello().items() if k != "t"}}],
            "out of turn",
        ),
        ([hello()], "closed its end before `bye`"),
    ],
)
def test_a_frame_the_turn_does_not_take_is_fatal_by_name(
    tmp_path: Path, frames: list[dict[str, Any]], named: str
) -> None:
    status, fake = serve(tmp_path, frames, ScriptedBackend(answering(NOTHING)))
    assert status == 1
    assert fake.received[-1]["t"] == "fatal"
    assert named in fake.received[-1]["reason"], fake.received[-1]


def test_an_invalid_answer_is_recorded_and_replays_to_the_same_fallback(tmp_path: Path) -> None:
    cassette = tmp_path / "cassette.jsonl"
    recorded = RecordingBackend(
        ScriptedBackend(answering("I would rather not answer in JSON.")),
        cassette,
        binding="local",
        model="fake-model",
    )
    (tmp_path / "a").mkdir()
    status, fake = serve(
        tmp_path / "a", [hello(), *lines_to_alice((100, "2")), {"t": "bye"}], recorded
    )
    assert status == 0
    assert fake.received[1]["handback"] == {"cause": "content", "consult": 1}, (
        "the layered fallback ran out: hand back, as content"
    )
    (first,) = read_decisions(tmp_path / "a" / "store" / "alice.decisions.jsonl")
    assert first.record.outcome == "fell_back"
    entries = Cassette.load(cassette).entries
    assert len(entries) == len(first.record.attempts) >= 2, (
        "every invalid answer the consult read is recorded"
    )

    (tmp_path / "b").mkdir()
    status, fake = serve(
        tmp_path / "b",
        [hello(), *lines_to_alice((100, "2")), {"t": "bye"}],
        ReplayBackend(Cassette.load(cassette)),
    )
    (second,) = read_decisions(tmp_path / "b" / "store" / "alice.decisions.jsonl")
    assert second.record == first.record


def test_the_summarize_gateway_shares_the_retry_then_stop_rule() -> None:
    backend = ScriptedBackend(lambda _: BackendFailure(reason="unreachable"))
    rule = Lockstep(attempts=3, sleep=_no_wait)
    social = ModelGateway(backend, Budget.of(BudgetPolicy(), MemoryLedger(), _Clock(), rule))
    summaries = social.sharing(SummaryBoundaryGateway)
    with pytest.raises(ModelUnavailable):
        run(summaries.complete(EntityKey("alice"), request("summarise this day")))
    assert backend.calls == 3


class _Clock:
    def now(self) -> int:
        return 1_700_000_000


def test_what_an_answer_lets_the_seat_perceive_is_absorbed(tmp_path: Path) -> None:
    """The facts an `answer` carries reach the memory home before the step ends: the next process's `ready` says so."""
    from milestone_d_cognition import talk_to

    def say_to_whoever(asked: CompletionRequest) -> Completion:
        people = talk_to(asked)
        choice: dict[str, object] = {
            "act": "say",
            "to": people[0],
            "words": "Hello.",
            "offer": None,
            "recalls": [],
        }
        return completion(json.dumps(choice) if people else NOTHING)

    from memory_fixtures import named

    bob = named(1, EntityId("5"), "Bob").model_dump(mode="json")
    talking = step(100, bob, spoke("2", speaker="5", at=100))
    talking["observation"]["entities"] = [
        {
            "id": "5",
            "entity_type": "person",
            "location": {
                "place": {"entity": PLACE, "entity_type": "place"},
                "local": None,
                "facing": None,
            },
            "tags": [],
            "components": [],
        }
    ]
    talking["observation"]["affordances"] = [
        {
            "action_type": "talk",
            "target": "5",
            "available": True,
            "unavailable_reason": None,
            "requirement": {
                "place": "any",
                "within_range": None,
                "requires_line_of_access": False,
                "requires_target_available": True,
            },
        }
    ]
    heard = spoke("9", speaker=OBSERVER, listener="5", utterance="Hello.", at=100)
    fake = FakeRun([hello(), talking, {"t": "bye"}])
    write = fake.write

    def answering_with_a_fact(line: str) -> None:
        write(line)
        frame = json.loads(line)
        if frame["t"] == "submit":
            answer = json.loads(fake._to_send[0])  # pyright: ignore[reportPrivateUsage]
            answer["perceived"], answer["through"] = [heard], "9"
            fake._to_send[0] = json.dumps(answer)  # pyright: ignore[reportPrivateUsage]

    fake.write = answering_with_a_fact  # type: ignore[method-assign]
    chosen = config(tmp_path)
    router = build_router(
        chosen,
        scripted=ScriptedBackend(say_to_whoever),
        lockstep=Lockstep(attempts=2, sleep=_no_wait),
    )

    async def serving() -> int:
        try:
            return await lockstep_host.serve(
                chosen,
                [LmSeat(key=EntityKey("alice"), memory=None)],
                router=router,
                store_dir=tmp_path / "store",
                channel=fake,
            )
        finally:
            await router.aclose()

    assert run(serving(), timeout_s=30) == 0
    assert "submit" in fake.kinds(), fake.received
    _, again = serve(tmp_path, [hello(), {"t": "bye"}], ScriptedBackend(answering(NOTHING)))
    assert again.received[0]["cursors"] == {"alice": "9"}


def _state_file(tmp_path: Path) -> Path:
    return tmp_path / "store" / "alice.lockstep.json"


@pytest.mark.parametrize("damage", ["deleted", "one step behind", "unreadable", "another world"])
def test_a_home_whose_seat_state_is_not_at_its_cursor_is_refused_by_name(
    tmp_path: Path, damage: str
) -> None:
    """Red team 751 R1: a stop between the home's write and the state file's, or a lost file, would resume into a
    different history in silence; it is refused by name instead. Each refusal R1 names has its own case: missing,
    one step behind (stale), unreadable, and written by another world at the same cursor (a store reused across two
    worlds: the other world's run wrote the file last)."""
    backend = ScriptedBackend(answering(NOTHING))
    serve(tmp_path, [hello(), *lines_to_alice((100, "2"), (130, "4")), {"t": "bye"}], backend)
    state = _state_file(tmp_path)
    if damage == "deleted":
        state.unlink()
    elif damage == "unreadable":
        state.write_text("{", encoding="utf-8")
    elif damage == "another world":
        written = json.loads(state.read_text(encoding="utf-8"))
        assert written["cursor"] == "4", "the same cursor: only the world differs"
        other = "ffeeddccbbaa99887766554433221100"
        state.write_text(json.dumps({**written, "world_instance": other}), encoding="utf-8")
    else:
        written = json.loads(state.read_text(encoding="utf-8"))
        state.write_text(json.dumps({**written, "cursor": "2"}), encoding="utf-8")
    status, fake = serve(tmp_path, [hello(), {"t": "bye"}], backend)
    assert status == 1
    assert fake.kinds() == ["fatal"]
    assert (
        "does not hold the seat's state at its memory home's cursor (fact 4)"
        in fake.received[0]["reason"]
    )
    reason = fake.received[0]["reason"]
    assert reason.startswith("SeatStateUnavailable: seat alice: "), reason
    assert str(state) in reason, "the refusal names the file"


def test_a_stop_before_a_consult_resumes_at_the_same_instant_and_consults_the_same_trigger(
    tmp_path: Path,
) -> None:
    failing = ScriptedBackend(lambda _: BackendFailure(reason="timeout"))
    status, fake = serve(tmp_path, [hello(), *lines_to_alice((100, "2"))], failing)
    assert (status, fake.kinds()) == (1, ["ready", "fatal"])
    # The run resumes at another instant: the waiting trigger would be consulted later than it was heard.
    working = ScriptedBackend(answering(NOTHING))
    status, fake = serve(tmp_path, [hello(), step(130), {"t": "bye"}], working)
    assert status == 1
    assert (
        "served through world second 100 (or stopped before a consult there)"
        in fake.received[-1]["reason"]
    )
    # A skipped instant that brings facts the home has not absorbed is another history.
    status, fake = serve(tmp_path, [hello(), *lines_to_alice((70, "3"))], working)
    assert status == 1
    assert "facts its memory has not absorbed" in fake.received[-1]["reason"]
    # The run resumes from its save's last journaled instant (70, served and empty), then reaches the stopped one:
    # 70 is answered `done` and changes nothing; at 100 the same trigger is consulted.
    status, fake = serve(tmp_path, [hello(), step(70), step(100), {"t": "bye"}], working)
    assert status == 0, fake.received
    assert [frame["t"] for frame in fake.received] == ["ready", "done", "done"]
    (decision,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert decision.input.trigger.kind == "spoken_to"
    assert decision.input.trigger.event == "2"
    assert decision.record.outcome == "chose"


def walking_step(at: int, *facts: dict[str, Any]) -> dict[str, Any]:
    """A step whose observation discloses my own walk."""
    frame = step(at, *facts)
    frame["observation"]["entities"] = [
        {
            "id": OBSERVER,
            "entity_type": "person",
            "location": None,
            "tags": [],
            "components": [
                {
                    "entity": OBSERVER,
                    "component_type": "walking",
                    "schema_version": 1,
                    "payload": {},
                }
            ],
        }
    ]
    return frame


def test_a_walking_instant_asks_no_stride_and_a_stop_before_its_consult_resumes_it(
    tmp_path: Path,
) -> None:
    """Red team 751 Q1, as `ARC-391` leaves it: the world walks a walk, so a step whose observation discloses my own
    walk submits no `walk-step`. A model that fails at that instant stops the run before anything is submitted, and
    stepping the instant again after the stop consults the waiting trigger once."""
    working = ScriptedBackend(answering(NOTHING))
    serve(tmp_path, [hello(), step(70, spoke("1", speaker="5", at=70)), {"t": "bye"}], working)
    failing = ScriptedBackend(lambda _: BackendFailure(reason="timeout"))
    status, fake = serve(
        tmp_path,
        [hello(), walking_step(100, spoke("3", speaker="5", at=100))],
        failing,
        accept=True,
    )
    assert (status, fake.kinds()) == (1, ["ready", "fatal"]), "no stride submitted"
    status, fake = serve(tmp_path, [hello(), walking_step(100), {"t": "bye"}], working, accept=True)
    assert status == 0, fake.received
    assert fake.kinds() == ["ready", "done"], "and none at the same instant again"
    decisions = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert [d.input.trigger.event for d in decisions] == ["1", "3"]

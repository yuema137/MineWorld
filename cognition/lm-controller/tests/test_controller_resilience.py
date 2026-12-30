"""The world stays valid under 30 % garbage, and a late answer is never spoken (S10 P6b, C13; pr-s10-p6 §§5.9, 6, 7, 8).

Scenario A (AP6-1, AP6-2, AP6-3, AP6-11, AP6-12): the seat runner, against the real server, answers visitor lines
through a seeded script that returns garbage on 30 % of attempts and a transport failure on 5 %. The draw is a pure
function of the attempt's index in the run (`draw_attempt`, D-P6b-43), so which attempts draw garbage is fixed before the
run, and the decision log's attempts are checked against that schedule one by one. A fallback hands Alice to her own
rule, which may walk her, so the visitor follows her current position before every line (D-P6b-43) and all `LINES`
lines are said. The assertions read the save, the decision log and the server's own tools (`mineworld inspect`,
`mineworld replay`), never the runner's memory. The save is then resumed by a second server, and every artefact is
scanned for provider concepts.

Scenario B (AP6-16, IC-3): a valid script holds its answer to the visitor's line until the visitor has walked out of
talk range (D-P6b-46: held by the test, not by a wall-clock delay assumed to outlast the walk). No line of Alice's is spoken after the visitor's departure, and the decision log records the local `not_offered`
drop, so the server never sees the request.

Assertions read artefacts only. The real-binary helpers below are copied from `test_controller_server.py` (C12): pytest's
private-name rule forbids importing them, and the copies keep C12's file unchanged (D-P6b-31).
"""

from __future__ import annotations

import asyncio
import json
import math
import sqlite3
import subprocess
import time
from collections.abc import Callable
from itertools import pairwise
from pathlib import Path
from typing import Any, cast

import pytest
from garbage import Drawn, draw_attempt
from mineworld_sdk import offers
from mineworld_sdk.session import Answered, SeatSession, open_socket
from mineworld_sdk.wire.contract import Accepted, ActionRequest, Observation
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import ActionTypeId, EntityId, EntityKey
from pydantic import JsonValue
from realserver import INVITE, REPOSITORY, Server, binary
from support import completion, run
from test_controller_server import (
    _count,  # pyright: ignore[reportPrivateUsage]
    _last_counters,  # pyright: ignore[reportPrivateUsage]
    _say,  # pyright: ignore[reportPrivateUsage]
)
from test_provider_scan import PATTERN

from mineworld_cognition.__main__ import serve
from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.config import CognitionConfig, build_router
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.failures import RATE_LIMITED
from mineworld_cognition.controller.log import DecisionRecord, read_decisions
from mineworld_cognition.controller.triggers import Pending

pytestmark = pytest.mark.real_binary

ALICE = EntityKey("alice")
VISITOR_LABEL = "Vera Lindgren"
"""The visitor's name (`worlds/social-cafe/people/visitor.yaml`): the label the model sees under "I can talk to"."""
ALICE_AT = (6000, 8000)
"""Alice's start in the cafe (`people/alice.yaml`). She is held by the seat runner, so she stays where she starts."""
WORDS = "Hello from the LM seat."
SAY = json.dumps({"act": "say", "to": VISITOR_LABEL, "words": WORDS, "offer": None, "recalls": []})
NOTHING = json.dumps({"act": "nothing", "to": None, "words": "", "offer": None, "recalls": []})
TALK = ActionTypeId("talk")
MOVE = ActionTypeId("move")
WALK_TO = ActionTypeId("walk-to")
STRIDE_MM = 2_000
IN_REACH_MM = 1_800
"""Inside the three-metre talk range the cafe offers (`people/visitor.yaml`)."""
PATIENCE_S = 30.0
HANDBACK_S = 10
"""The runner's `handback_s` here: after a consult that falls back, the seat is the fallback's for this long."""
HANDBACK_OUTCOMES = frozenset({"fell_back", "budget", "disconnected"})
"""The outcomes after which the runner hands the seat back (`seat.FALLBACK_OUTCOMES`)."""
HOLD_S, PACE_S = 3, 1
LINES = 15
"""Scenario A: the visitor's lines (AP6-1, AP6-3)."""
GARBAGE_PERMILLE = 300
FAILURE_PERMILLE = 50
SEED = 7
MAX_CALLS = 5
"""AP6-2: no consult makes more than `max_calls` model calls (the default, `[controller] max_calls`)."""
CALLS_PER_WALL_HOUR = 2 * LINES * MAX_CALLS
"""Scenario A's `[budgets] calls_per_wall_hour`. The scenario is about garbage and failure (AP6-1/2/3), not the budget,
so it must not run out: each line starts a consult, other consults (greetings) come at most about one per line, and
each makes at most `MAX_CALLS` calls. With the default of 20, the seeded schedule spent the budget by about line 11
every run (#793), and each later line ended `budget`. Each such line handed the seat back for `handback_s` and made
the next line's 30 s wait cover a rejoin, which is the server's timing, not the runner's. Budget refusals have their
own tests (`test_budget.py`); this scenario asserts that it saw none."""
TERMINAL = frozenset({"acted", "chose", "fell_back", "budget", "disconnected", "dropped"})
"""The terminal outcomes of a consult (`consult.ConsultOutcome`)."""
MARKER = "<<<"
"""The leak kind's marker (`tests/garbage.py`): no utterance in the world may carry it (AP6-1)."""
MOVES = frozenset({"move", "walk-step", "walk-to"})
"""Request types the LM seat must never submit (I-P6-3, AP6-11)."""
DELAY_S = 3
"""Scenario B: the base of the quiet window before the line (`_quiet`), the longest a greeting may take to end."""
SETTLE_S = 1.5
"""Seconds the test lets Alice's view settle after the visitor is in reach, before a line is said. The seat's prompt is
built from its newest observation, which can trail the visitor's own view by a frame (D-P6b-30)."""
START = (1610, 600)
"""The visitor's start (`people/visitor.yaml`): 8.6 m from Alice, outside the three-metre talk range."""


def _text(request: CompletionRequest) -> str:
    return "\n".join(message.text for message in request.messages)


def _talkable(text: str) -> bool:
    return any(
        line.startswith("I can talk to:") and VISITOR_LABEL in line for line in text.splitlines()
    )


def _config(handback_s: int = 10, calls_per_wall_hour: int | None = None) -> CognitionConfig:
    budgets = (
        {}
        if calls_per_wall_hour is None
        else {"budgets": {"calls_per_wall_hour": calls_per_wall_hour}}
    )
    return CognitionConfig.model_validate(
        {
            **budgets,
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
            "controller": {"handback_s": handback_s, "consult_deadline_s": 20},
        }
    )


def _start_with(
    server: Server, store: Path, backend: ScriptedBackend, calls_per_wall_hour: int | None = None
) -> asyncio.Task[None]:
    """The seat runner for Alice, in-process, against `server` and `backend`."""
    config = _config(handback_s=HANDBACK_S, calls_per_wall_hour=calls_per_wall_hour)
    router = build_router(config, scripted=backend)
    return asyncio.create_task(
        serve(
            config,
            [LmSeat(key=ALICE, memory=None)],
            router=router,
            invite=Invite(INVITE),
            url=server.url,
            store_dir=store,
        )
    )


async def _stop(task: asyncio.Task[None]) -> None:
    """Cancels the runner as Ctrl-C does, so it leaves Alice's seat first (`SeatRunner._leave_on_stop`)."""
    task.cancel()
    await asyncio.gather(task, return_exceptions=True)


async def _wait_for(predicate: Callable[[], bool], what: str, within: float = PATIENCE_S) -> None:
    deadline = time.monotonic() + within
    while not predicate():
        if time.monotonic() > deadline:
            pytest.fail(f"{what} did not happen within {within:.0f} s")
        await asyncio.sleep(0.1)


async def _visitor(url: str) -> SeatSession:
    connection = await open_socket(url)
    return await SeatSession.join(
        connection, seat=EntityKey("visitor"), invite=Invite(INVITE), nickname="visitor-probe"
    )


def _alice_id(observation: Observation) -> EntityId:
    for entity in observation.entities:
        for record in entity.components:
            if record.component_type == "display-name" and isinstance(record.payload, dict):
                if record.payload.get("name") == "Alice Moreau":
                    return entity.id
    pytest.fail("Alice is not named in the visitor's observation")


def _strides(start: tuple[int, int], end: tuple[int, int]) -> list[tuple[int, int]]:
    """The fewest equal strides of at most `STRIDE_MM` from `start` to `end`, integer arithmetic."""
    (x0, y0), (x1, y1) = start, end
    count = max(1, math.ceil(math.hypot(x1 - x0, y1 - y0) / STRIDE_MM))
    while True:
        points = [
            (x0 + (x1 - x0) * k // count, y0 + (y1 - y0) * k // count) for k in range(count + 1)
        ]
        if all(math.dist(a, b) <= STRIDE_MM for a, b in pairwise(points)):
            return points[1:]
        count += 1


async def _walk_to(visitor: SeatSession, goal: tuple[int, int]) -> None:
    """Walks the visitor to `goal` in the cafe: every stride offered and accepted (the walk itself takes longer)."""
    where = (await visitor.changed()).observation.self_location
    assert where is not None and where.local is not None, "the visitor has a position in the cafe"
    place = where.place.entity
    for step_x, step_y in _strides((where.local.x, where.local.y), goal):
        observation = (await visitor.changed()).observation
        request = offers.request(
            observation,
            MOVE,
            target=None,
            payload={
                "to": {
                    "place": {"entity": place, "entity_type": "place"},
                    "local": {"x": step_x, "y": step_y, "z": 0},
                    "facing": None,
                }
            },
        )
        outcome = await visitor.submit(request)
        assert isinstance(outcome, Answered) and isinstance(outcome.result, Accepted), (
            f"a stride to ({step_x}, {step_y}) was not accepted: {outcome}"
        )


async def _walk_into_reach(visitor: SeatSession) -> None:
    """Walks the visitor to within `IN_REACH_MM` of Alice's start, every stride offered and accepted."""
    where = (await visitor.changed()).observation.self_location
    assert where is not None and where.local is not None, "the visitor has a position in the cafe"
    x, y = where.local.x, where.local.y
    ax, ay = ALICE_AT
    distance = math.hypot(ax - x, ay - y)
    goal = (
        ax - round((ax - x) * IN_REACH_MM / distance),
        ay - round((ay - y) * IN_REACH_MM / distance),
    )
    await _walk_to(visitor, goal)


async def _talk_offered(visitor: SeatSession, alice: EntityId) -> bool:
    observation = (await visitor.changed()).observation
    return any(
        a.action_type == TALK and a.target == alice and a.available for a in observation.affordances
    )


def _alice_in(observation: Observation, alice: EntityId) -> tuple[int, int] | None:
    """Alice's position, when the visitor perceives her in the visitor's own place now."""
    here = observation.self_location
    for entity in observation.entities:
        where = entity.location
        if entity.id == alice and where is not None and where.local is not None:
            if here is not None and where.place == here.place:
                return where.local.x, where.local.y
    return None


def _arrivals(save: Path, alice: EntityId) -> list[str]:
    """The place of each of Alice's `arrived` facts in the save, oldest first (read-only)."""
    connection = sqlite3.connect(f"file:{save / 'world.sqlite'}?mode=ro", uri=True)
    try:
        rows = connection.execute("SELECT revision, fact FROM facts ORDER BY revision").fetchall()
    finally:
        connection.close()
    places: list[str] = []
    for _, blob in rows:
        fact = cast(dict[str, object], json.loads(bytes(blob)))
        if fact.get("event_type") != "arrived":
            continue
        outer = cast(dict[str, object], fact["payload"])
        inner = cast(dict[str, object], json.loads(bytes(cast(list[int], outer["payload"]))))
        person = cast(dict[str, object], inner["person"])
        if str(person["entity"]) == str(alice):
            location = cast(dict[str, object], inner["location"])
            places.append(str(cast(dict[str, object], location["place"])["entity"]))
    return places


def _place_of(save: Path, alice: EntityId) -> str | None:
    """The place of Alice's newest `arrived` fact: where she is when the visitor cannot perceive her, because her own
    rule walked her out of the visitor's place (D-P6b-43)."""
    places = _arrivals(save, alice)
    return places[-1] if places else None


def _toward(here: tuple[int, int], there: tuple[int, int]) -> tuple[int, int] | None:
    """The next stride (at most `STRIDE_MM`) from `here` to `IN_REACH_MM` short of `there`; `None` once within it."""
    distance = math.dist(here, there)
    left = distance - IN_REACH_MM
    if left <= 100:
        return None
    share = min(left, STRIDE_MM - 2) / distance
    return (
        here[0] + int((there[0] - here[0]) * share),
        here[1] + int((there[1] - here[1]) * share),
    )


def _talk_in(observation: Observation, alice: EntityId) -> bool:
    return any(
        a.action_type == TALK and a.target == alice and a.available for a in observation.affordances
    )


async def _follow_into_reach(visitor: SeatSession, alice: EntityId, save: Path) -> None:
    """Follows Alice until talk to her is offered (D-P6b-43). A fallback hands her to her own rule, which may walk
    her, even out of the cafe: her yaml start is not where she is. In the visitor's place she is followed by
    movement's `walk-to` her (a walk to a person, which follows her); in another place (read from the save) the
    visitor walks there through movement's `walk-to`. The world walks both (`ARC-391`). A refused request is planned
    again from the next observation."""
    deadline = time.monotonic() + PATIENCE_S
    last = "no request was refused"
    walking_to: str | None = None
    while True:
        frame = await visitor.changed()
        observation = frame.observation
        if _talk_in(observation, alice):
            return
        there = _alice_in(observation, alice)
        where = observation.self_location
        assert where is not None and where.local is not None, "the visitor has a position"
        if time.monotonic() > deadline:
            pytest.fail(
                f"talk to Alice was not offered within {PATIENCE_S:.0f} s of following her "
                f"(Alice at {there} in place {_place_of(save, alice)}, visitor {where}; {last})"
            )
        here = (where.local.x, where.local.y)
        requests: list[ActionRequest] = []
        if there is not None:
            # In her place she is followed by movement's own walk to a person (`walk-to` with `person`, ARC-75),
            # which routes round the furniture and follows her, and which the world walks (ARC-391): straight
            # strides drawn here crossed solids and outran the host's request budget (`rate_limited`).
            if _toward(here, there) is not None:
                if walking_to != alice:
                    follow: JsonValue = {"person": {"entity": alice, "entity_type": "person"}}
                    requests.append(
                        offers.request(observation, WALK_TO, target=None, payload={"to": follow})
                    )
                    walking_to = alice
        else:
            place = _place_of(save, alice)
            if place is not None and place != where.place.entity:
                if walking_to != place:
                    enter: JsonValue = {
                        "place": {
                            "place": {"entity": place, "entity_type": "place"},
                            "local": None,
                            "facing": None,
                        }
                    }
                    requests.append(
                        offers.request(observation, WALK_TO, target=None, payload={"to": enter})
                    )
                    walking_to = place
        if not requests:
            # In reach, or Alice's move not yet in the save: wait for the next frame, then look again.
            await asyncio.wait_for(visitor.changed(frame.seq), 30)
            continue
        for request in requests:
            outcome = await visitor.submit(request)
            if not (isinstance(outcome, Answered) and isinstance(outcome.result, Accepted)):
                last = f"{request.action_type} from {here} toward Alice ({there}) was refused: {outcome}"
                walking_to = None
                break
        await asyncio.wait_for(visitor.changed(frame.seq), 30)


async def _say_to_alice(visitor: SeatSession, alice: EntityId, save: Path, text: str) -> None:
    """Follows Alice into reach, lets her view settle, and says `text` to her; a line refused because she walked out
    of reach meanwhile is said again after following her (D-P6b-43)."""
    deadline = time.monotonic() + PATIENCE_S
    while True:
        await _follow_into_reach(visitor, alice, save)
        await asyncio.sleep(SETTLE_S)
        observation = (await visitor.changed()).observation
        if _talk_in(observation, alice):
            request = offers.request(observation, TALK, target=alice, payload={"utterance": text})
            outcome = await visitor.submit(request)
            if isinstance(outcome, Answered) and isinstance(outcome.result, Accepted):
                return
        if time.monotonic() > deadline:
            pytest.fail(f"the visitor's line {text!r} was not accepted within {PATIENCE_S:.0f} s")


async def _talk_available(visitor: SeatSession, alice: EntityId) -> None:
    deadline = time.monotonic() + PATIENCE_S
    while not await _talk_offered(visitor, alice):
        if time.monotonic() > deadline:
            pytest.fail(
                f"no observation with talk to Alice available arrived within {PATIENCE_S:.0f} s"
            )
        await asyncio.sleep(0.2)


async def _await_record(store: Path, before: int, what: str) -> None:
    """Waits until the decision log holds more than `before` records."""
    await _wait_for(lambda: len(_decisions(store)) > before, what)


def _decisions(store: Path) -> list[DecisionRecord]:
    path = store / "alice.decisions.jsonl"
    return read_decisions(path) if path.exists() else []


def _log_end(store: Path, rows: int = 8) -> str:
    """The last `rows` rows of Alice's decision log for a failure's output, without the prompts (some 25 KB each)."""
    path = store / "alice.decisions.jsonl"
    if not path.exists():
        return "(no decision log)"
    lines = path.read_text(encoding="utf-8", errors="replace").splitlines()
    return "\n".join(
        [f"({len(lines)} rows in all)", *(_without_prompt(line)[:2000] for line in lines[-rows:])]
    )


def _without_prompt(line: str) -> str:
    """One row of the log: a decision without its page and its request, anything else as it stands."""
    try:
        row = json.loads(line)
        if row["kind"] != "decision":
            return line
        shown = {key: value for key, value in row.items() if key not in ("input", "record")}
        shown["at"] = row["input"]["situation"]["at"]
        shown["trigger"] = row["input"]["trigger"]
        shown["record"] = {key: value for key, value in row["record"].items() if key != "request"}
        return json.dumps(shown, ensure_ascii=False)
    except (ValueError, KeyError, TypeError, AttributeError):
        return (
            line  # a row cut short or of another shape must not hide the failure that is being told
        )


def _latest(save: Path) -> int:
    """The newest journal revision of the save (read-only)."""
    connection = sqlite3.connect(f"file:{save / 'world.sqlite'}?mode=ro", uri=True)
    try:
        (revision,) = connection.execute("SELECT MAX(revision) FROM journal").fetchone()
    finally:
        connection.close()
    return int(revision or 0)


def _talkable_script(request: CompletionRequest) -> str:
    return SAY if _talkable(_text(request)) else NOTHING


def _schedule(count: int) -> list[Drawn]:
    """What the first `count` model calls of scenario A draw, known before the run (D-P6b-43)."""
    return [
        draw_attempt(SEED, attempt, GARBAGE_PERMILLE, FAILURE_PERMILLE, "")[0]
        for attempt in range(count)
    ]


class _AttemptDraws:
    """Scenario A's script: the n-th model call draws `draw_attempt(SEED, n, …)`, over the valid answer, which is `SAY`
    only while the visitor is talkable. The draw is keyed by the attempt's index, not by the prompt, so how much
    garbage a run draws does not depend on timing (D-P6b-43). `drawn` is what each call drew, in call order."""

    def __init__(self, prompts: list[str]) -> None:
        self.prompts = prompts
        self.drawn: list[Drawn] = []

    def __call__(self, request: CompletionRequest) -> Completion | BackendFailure:
        text = _text(request)
        self.prompts.append(text)
        valid = SAY if _talkable(text) else NOTHING
        kind, answer = draw_attempt(
            SEED, len(self.drawn), GARBAGE_PERMILLE, FAILURE_PERMILLE, valid
        )
        self.drawn.append(kind)
        return answer


class _PreemptedCalls:
    """The model calls of preempted consults, as index ranges into a script's draws (#813). A consult that a person's
    newer words preempt (`Pending.unless_preempted`) is abandoned with no decision record, so the calls it already made
    are drawn but never logged: a preemption after a call removes that call from the middle of the log, not its end."""

    def __init__(self, drawn: list[Drawn]) -> None:
        self.drawn = drawn
        self.ranges: list[tuple[int, int]] = []
        self.slots: set[int] = set()
        """The pending slots (one per LM seat) that ran consults: the cut assumes one (`_loggable`)."""

    def wrap(self, run: Any) -> Any:  # noqa: ANN401
        """`Pending.unless_preempted`, recording the draws made while each preempted consult ran."""
        ranges, drawn = self.ranges, self.drawn

        async def tracked(pending: Pending, consult: Any, current: Any) -> Any:  # noqa: ANN401
            self.slots.add(id(pending))
            start, before = len(drawn), pending.preempted
            result = await run(pending, consult, current)
            if pending.preempted > before:
                ranges.append((start, len(drawn)))
            return result

        return tracked


def _loggable(drawn: list[Drawn], preempted: list[tuple[int, int]]) -> list[Drawn]:
    """The draws a decision log can hold: every draw but exactly the calls of preempted consults.

    Precondition: one LM seat drives the script. Its consults then run one at a time, so the draws made while a
    preempted consult ran are that consult's alone. With two seats another seat's calls could fall inside the range.
    Scenario A asserts it (`_PreemptedCalls.slots`)."""
    cut = {index for start, end in preempted for index in range(start, end)}
    return [draw for index, draw in enumerate(drawn) if index not in cut]


def _logged_draws(records: list[DecisionRecord]) -> list[Drawn]:
    """What each model call the decision log records drew, read back from its attempt, in log order: a content
    failure is a garbage draw, an `unreachable` transport failure a failure draw, anything else (no failure, or a
    semantic or frame failure of a valid answer) a valid draw. A budget refusal and a `rate_limited` resend made no
    model call and are skipped. The seat runs one consult at a time, so log order is call order."""
    drawn: list[Drawn] = []
    for record in records:
        for attempt in record.record.attempts:
            failure = attempt.failure
            if failure is not None and (failure.cls == "budget" or failure.reason == RATE_LIMITED):
                continue
            if failure is not None and failure.cls == "content":
                drawn.append("garbage")
            elif (
                failure is not None
                and failure.cls == "transport"
                and failure.reason == "unreachable"
            ):
                drawn.append("failure")
            else:
                drawn.append("valid")
    return drawn


def _valid(request: CompletionRequest) -> Completion | BackendFailure:
    return completion(_talkable_script(request))


class _HeldBackend(ScriptedBackend):
    """Scenario B's model: answers at once until `hold()`, then keeps every answer until `release()`. The line's
    answer is late because the test holds it until the visitor has left talk range, not because a wall-clock delay
    is assumed to outlast the walk (a slow runner walked out after the answer, D-P6b-46)."""

    calls: int

    def __init__(self, script: Callable[[CompletionRequest], Completion | BackendFailure]) -> None:
        super().__init__(script)
        self._answer = script
        self._open = asyncio.Event()
        self._open.set()

    def hold(self) -> None:
        self._open.clear()

    def release(self) -> None:
        self._open.set()

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.calls += 1
        await self._open.wait()
        return self._answer(request)


async def _frames_after(visitor: SeatSession, count: int) -> None:
    """Waits for `count` newer observations on the visitor's stream: the server sweeps every seat in one pass, so
    Alice's seat has been sent the same ticks (world time, not a wall-clock guess)."""
    seen = await visitor.changed()
    for _ in range(count):
        seen = await asyncio.wait_for(visitor.changed(seen.seq), 30)


async def _quiet(backend: ScriptedBackend, store: Path) -> None:
    """Returns once the seat has neither asked the model nor logged a consult for `DELAY_S + SETTLE_S` seconds: no
    consult is in flight and none is pending."""
    seen = (backend.calls, len(_decisions(store)))
    since = time.monotonic()
    while time.monotonic() - since < DELAY_S + SETTLE_S:
        await asyncio.sleep(0.2)
        state = (backend.calls, len(_decisions(store)))
        if state != seen:
            seen, since = state, time.monotonic()


def _find(node: object, key: str) -> str | None:
    """The first string under `key` anywhere in a JSON value."""
    if isinstance(node, dict):
        for name, value in cast(dict[str, object], node).items():
            if name == key and isinstance(value, str):
                return value
            found = _find(value, key)
            if found is not None:
                return found
    if isinstance(node, list):
        for item in cast(list[object], node):
            found = _find(item, key)
            if found is not None:
                return found
    return None


def _utterance(request: ActionRequest) -> str | None:
    return _find(request.model_dump(mode="json"), "utterance")


def _spoken_after(save: Path, after: int) -> list[tuple[int, str, str]]:
    """(revision, speaker, utterance) of each `spoke` fact of the save after revision `after` (read-only)."""
    connection = sqlite3.connect(f"file:{save / 'world.sqlite'}?mode=ro", uri=True)
    try:
        rows = connection.execute("SELECT revision, fact FROM facts").fetchall()
    finally:
        connection.close()
    spoken: list[tuple[int, str, str]] = []
    for revision, blob in rows:
        if int(revision) <= after:
            continue
        fact = cast(dict[str, object], json.loads(bytes(blob)))
        if fact.get("event_type") != "spoke":
            continue
        outer = cast(dict[str, object], fact["payload"])
        inner = cast(dict[str, object], json.loads(bytes(cast(list[int], outer["payload"]))))
        speaker = cast(dict[str, object], inner["speaker"])
        spoken.append((int(revision), str(speaker["entity"]), str(inner["utterance"])))
    return spoken


def _inspect_and_replay(save: Path) -> tuple[int, int]:
    """The exit codes of `mineworld inspect` and `mineworld replay` over the save (an argument list, never a shell)."""
    inspected = subprocess.run(
        [str(binary()), "inspect", str(save)],
        cwd=REPOSITORY,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=120,
        check=False,
    )
    replayed = subprocess.run(
        [str(binary()), "replay", str(REPOSITORY / "worlds" / "social-cafe"), "--save", str(save)],
        cwd=REPOSITORY,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=600,
        check=False,
    )
    for result in (inspected, replayed):
        if result.returncode != 0:
            print(result.stdout, result.stderr)
    return inspected.returncode, replayed.returncode


def _assert_provider_free(store: Path, prompts: list[str]) -> None:
    """AP6-12 over the artefacts this scenario writes: the decision log and the store files, and every prompt sent."""
    texts = [
        path.read_bytes().decode("utf-8", "replace") for path in store.iterdir() if path.is_file()
    ]
    texts.extend(prompts)
    for text in texts:
        found = PATTERN.search(text)
        assert found is None, f"AP6-12: a provider concept {found.group(0)!r} is in an artefact"


def test_a_the_world_stays_valid_under_thirty_percent_garbage_and_five_percent_failure(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """AP6-1 (no garbage reaches the world), AP6-2 (one terminal outcome per consult, at most `max_calls` calls),
    AP6-3 (inspect and replay succeed; the save resumes), AP6-11 (no movement request), AP6-12 (no provider concept).
    AP6-2's duration half is not a logged field (D-P6b-29)."""
    save = tmp_path / "save"
    store = tmp_path / "store"
    prompts: list[str] = []
    welcomes: list[float] = []
    script = _AttemptDraws(prompts)
    preempted = _PreemptedCalls(script.drawn)
    monkeypatch.setattr(Pending, "unless_preempted", preempted.wrap(Pending.unless_preempted))
    rejoins: list[float] = []
    """For each handback, seconds from the test seeing its record to the runner's rejoin (printed)."""
    """When each of the runner's joins to Alice's seat was welcomed: a rejoin after a handback adds one."""
    join = SeatSession.join

    async def counted(_: type[SeatSession], *args: Any, **kwargs: Any) -> SeatSession:  # noqa: ANN401
        session = await join(*args, **kwargs)
        if kwargs.get("seat") == ALICE:
            welcomes.append(time.monotonic())
        return session

    monkeypatch.setattr(SeatSession, "join", classmethod(counted))
    server = Server(save)
    try:

        async def scenario() -> tuple[EntityId, int]:
            task = _start_with(server, store, ScriptedBackend(script), CALLS_PER_WALL_HOUR)
            await _wait_for(lambda: (store / "alice.resume").exists(), "the runner joined Alice")
            visitor = await _visitor(server.url)
            said = 0
            async with visitor:
                # Read at join, before any consult: no fallback has walked Alice yet, so she is at the counter.
                alice = _alice_id((await visitor.changed()).observation)
                await _follow_into_reach(visitor, alice, server.save)
                for line in range(LINES):
                    # A fallback hands Alice to her own rule, which may walk her: the visitor follows her current
                    # position before every line, so every line is said (D-P6b-43).
                    before = len(_decisions(store))
                    await _say_to_alice(visitor, alice, server.save, f"Line {line}.")
                    said += 1
                    joined = len(welcomes)
                    # This line's own record, by its words: Alice's `arrived` consult logs one too, so a count let
                    # each line's wait end on the line before it, and a handback was noticed a line late (#879).
                    await _wait_for(
                        lambda words=f"Line {line}.": any(
                            r.input.trigger.words == words for r in _decisions(store)
                        ),
                        f"a consult for line {line}",
                    )
                    if any(
                        r.record.outcome in HANDBACK_OUTCOMES for r in _decisions(store)[before:]
                    ):
                        handed_back = time.monotonic()
                        # The seed's five percent failure ends a consult `fell_back`, and the runner hands the seat
                        # back for `HANDBACK_S`. Wait for its rejoin (a new welcome) before the next line, so that each
                        # line's wait covers a consult, not a handback. A rejoin slower than the handback plus the
                        # patience is the server's join, named here (#760/#767).
                        await _wait_for(
                            lambda before=joined: len(welcomes) > before,
                            f"the runner's rejoin after the handback at line {line} (#760)",
                            HANDBACK_S + PATIENCE_S,
                        )
                        rejoins.append(round(welcomes[joined] - handed_back, 3))
            await _stop(task)
            return alice, said

        # The seed's schedule draws garbage within the first `LINES` calls, and every line starts a consult that
        # makes at least one call: so the run draws garbage whatever its timing (D-P6b-43).
        assert "garbage" in _schedule(LINES), (
            "AP6-1: the seed draws no garbage in the first LINES calls"
        )
        try:
            alice, said = run(scenario(), timeout_s=300)
        except BaseException:
            # #813: a failure says whether the server was still running and what it wrote, so a dropped session or a
            # missing consult can be told apart from a server that stopped. The decision log says what the seat did
            # meanwhile; pytest deletes the file itself after a few runs.
            code = server.exit_code()
            print(
                f"scenario A failed; the server is {'running' if code is None else f'gone (exit {code})'}; "
                f"its stderr ends:\n{server.stderr()[-8000:]}\n"
                f"Alice's decision log ends:\n{_log_end(store)}",
                flush=True,
            )
            raise
        # AP6-3 is about the save the run left: the server stops before it is inspected, replayed and
        # resumed (D-P6b-42). Inspected live, the server's own commits raced the inspection's two passes.
        server.stop()
        records = _decisions(store)
        requests = [
            record.record.request for record in records if record.record.request is not None
        ]
        spoken = _spoken_after(server.save, 0)
        moved = _arrivals(server.save, alice)
        inspect_code, replay_code = _inspect_and_replay(server.save)
        outcomes = sorted({record.record.outcome for record in records})
        logged = _logged_draws(records)
        garbage = logged.count("garbage")
        print(
            f"AP6-1/2/3: {said} lines said, {len(records)} consults, outcomes {outcomes}, {len(requests)} acted, "
            f"handback-to-rejoin {rejoins} s, "
            f"{garbage} content failures logged of {len(logged)} logged calls, {len(script.drawn)} calls drawn "
            f"{script.drawn}; Alice's spoke facts {len(spoken)}; Alice's arrivals {len(moved)} in places "
            f"{sorted(set(moved))}; "
            f"inspect exit {inspect_code}, replay exit {replay_code}"
        )
        assert said == LINES, "the visitor did not say every line: the scenario did not run in full"
        assert "budget" not in outcomes, (
            f"scenario A ran out of its budget: it tests garbage and failure, not the budget; its CALLS_PER_WALL_HOUR is "
            f"{CALLS_PER_WALL_HOUR} and {len(script.drawn)} calls were drawn"
        )
        # Each call drew what the schedule fixed for its index before the run, and every logged call is read back
        # as that draw. The calls of a preempted consult are never logged (#813), and a call the stop cut short is
        # not logged either, so the log is a prefix of the draws without exactly those of preempted consults.
        assert len(preempted.slots) <= 1, (
            f"scenario A drives one LM seat, as `_loggable` assumes, but {len(preempted.slots)} consulted"
        )
        assert len(preempted.ranges) == _count(_last_counters(store), "preempted_consults"), (
            f"the preempted consults seen ({preempted.ranges}) are not the runner's count"
        )
        assert script.drawn == _schedule(len(script.drawn)), (
            f"AP6-3: the calls did not draw the seeded per-attempt schedule ({script.drawn})"
        )
        assert logged == _loggable(script.drawn, preempted.ranges)[: len(logged)], (
            "AP6-1/AP6-3: the decision log's attempts do not match the seeded per-attempt draws "
            f"(logged {logged}, drawn {script.drawn}, preempted consults' calls {preempted.ranges})"
        )
        assert len(logged) >= LINES, "AP6-2: fewer logged model calls than visitor lines"
        assert garbage >= 1, "AP6-1: no garbage was drawn, so the scenario proves nothing"
        assert len(records) >= said, "AP6-2: every visitor line must reach the engine"
        assert all(record.record.outcome in TERMINAL for record in records), (
            "AP6-2: a consult ended without a terminal outcome"
        )
        assert all(len(record.record.attempts) <= MAX_CALLS for record in records), (
            "AP6-2: a consult made more than max_calls model calls"
        )
        assert all(_utterance(request) == WORDS for request in requests), (
            "AP6-1: a request the seat submitted is not the scripted valid line"
        )
        assert requests == [] or any(
            speaker == str(alice) and text == WORDS for _, speaker, text in spoken
        ), "AP6-1: the seat acted but Alice was not heard saying the scripted line"
        assert not any(MARKER in text for _, _, text in spoken), (
            "AP6-1: a garbage marker reached the world"
        )
        assert all(str(request.action_type) not in MOVES for request in requests), (
            "AP6-11: the seat submitted a movement request"
        )
        assert inspect_code == 0, "AP6-3: mineworld inspect did not resolve every cause"
        assert replay_code == 0, "AP6-3: mineworld replay did not reproduce the save"
        resumed = Server(save)
        resumed.stop()
        _assert_provider_free(store, prompts)
    finally:
        server.stop()


def test_b_a_late_answer_after_the_visitor_walks_out_is_dropped_locally(tmp_path: Path) -> None:
    """AP6-16 (IC-3): with the answer held until the visitor is out of range (D-P6b-46), no Alice `spoke`
    fact follows the visitor's departure, the decision log records the local `not_offered` drop, and the consult that
    dropped the line submitted nothing. M-P6-8 (a `Say` without `offers.request`) turns this red: the server refuses
    the unchecked talk, which the pre-line check reports."""
    save = tmp_path / "save"
    store = tmp_path / "store"
    server = Server(save)
    try:

        async def scenario() -> tuple[int, EntityId]:
            backend = _HeldBackend(_valid)
            task = _start_with(server, store, backend)
            await _wait_for(lambda: (store / "alice.resume").exists(), "the runner joined Alice")
            visitor = await _visitor(server.url)
            async with visitor:
                await _walk_into_reach(visitor)
                alice = _alice_id((await visitor.changed()).observation)
                await _talk_available(visitor, alice)
                # The consults the visitor's arrival started (greetings, each in flight for the whole delay) end first,
                # so the line below is the only consult the snapshot can see end.
                await _quiet(backend, store)
                refused = [a for r in _decisions(store) for a in r.answers if a != "accepted"]
                assert not refused, (
                    "AP6-16: the seat submitted a request the server refused before the line "
                    f"({refused}); an out-of-reach talk is a local drop, not a server refusal"
                )
                await _talk_available(visitor, alice)
                before = len(_decisions(store))
                asked = backend.calls
                backend.hold()
                await _say(visitor, alice, "Good morning.")
                # The walk starts only once the model holds the request (the consult is in flight, in range).
                await _wait_for(lambda: backend.calls > asked, "the model was asked", within=20)
                await _walk_to(visitor, START)
                departed = _latest(server.save)
                assert not await _talk_offered(visitor, alice), (
                    "the visitor did not leave talk range"
                )
                # Alice's own view trails the visitor's by up to a frame (D-P6b-30): two more sweeps, then the answer.
                await _frames_after(visitor, 2)
                backend.release()
                await _await_record(store, before, "the held consult to end")
            await _stop(task)
            return departed, alice

        departed, alice = run(scenario(), timeout_s=180)
        late = [
            spoken for spoken in _spoken_after(server.save, departed) if spoken[1] == str(alice)
        ]
        records = _decisions(store)
        dropped_locally = [
            record
            for record in records
            if any(
                attempt.failure is not None and attempt.failure.reason == "not_offered"
                for attempt in record.record.attempts
            )
        ]
        print(
            f"AP6-16: visitor out of range after revision {departed}; Alice's spoke facts after it {len(late)}; "
            f"local not_offered records {len(dropped_locally)}; submits answered by the server "
            f"{[record.answers for record in records if record.answers]} (the greeting's, before the departure)"
        )
        assert not late, "AP6-16: Alice spoke after the visitor walked out of range"
        assert dropped_locally, "AP6-16: the decision log has no local not_offered drop"
        assert all(not record.answers for record in dropped_locally), (
            "AP6-16: the consult that dropped the line still submitted a request to the server"
        )
    finally:
        server.stop()


def test_a_consult_preempted_after_its_call_takes_exactly_that_call_out_of_the_loggable_draws() -> (
    None
):
    """#813: scenario A compares the decision log with the seeded draws. A consult preempted after it made a call has no
    record, so that call must leave the comparison, and only that call. Here a real `Pending` preempts a consult that
    has drawn one call (an arrival greeting overtaken by a person's words), between two consults that run to their
    end."""
    from mineworld_sdk.wire.ids import EntityId, EventId

    from mineworld_cognition.controller.prompt import Trigger

    drawn: list[Drawn] = []
    tracker = _PreemptedCalls(drawn)
    run_consult = tracker.wrap(Pending.unless_preempted)
    vera = EntityId("20")
    arrived = Trigger(event=EventId("1"), kind="arrived", speaker=vera, words="")
    line = Trigger(event=EventId("2"), kind="spoken_to", speaker=vera, words="Morning")

    async def consult(draw: Drawn, then: float) -> str:
        drawn.append(draw)  # the model call
        await asyncio.sleep(then)  # e.g. its submit, still waiting
        return "done"

    async def scenario() -> list[object]:
        pending = Pending()
        results: list[object] = [await run_consult(pending, consult("valid", 0), line)]
        greeting = asyncio.ensure_future(run_consult(pending, consult("garbage", 5), arrived))
        await asyncio.sleep(0.05)
        pending.offer(line, 3, 0.0)
        results.append(await asyncio.wait_for(greeting, 2))
        await pending.take()
        results.append(await run_consult(pending, consult("valid", 0), line))
        return results

    assert run(scenario()) == ["done", None, "done"]
    assert tracker.ranges == [(1, 2)], "the greeting's one call, drawn second"
    assert _loggable(drawn, tracker.ranges) == ["valid", "valid"]
    assert _loggable(["valid", "garbage", "garbage", "valid"], [(1, 3)]) == ["valid", "valid"]

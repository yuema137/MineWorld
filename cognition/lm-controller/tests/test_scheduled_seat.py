"""Scheduled acts on a hosted `lm` seat, over the fake server (`pr-scheduled-acts.md` §4.3; red team 799 R2; D-SA-1).

The real `SeatRunner` with one scheduled `publish-notice`, against a scripted connection whose observations offer
`publish-notice`. Assertions read the wire (what the runner submitted) and the decision log, never its memory.

```text
a delayed observation   after the submit, an observation computed before it (no notice, `acted_through` short of
                        it) arrives first: no second submit; then the answer, then an observation showing the
                        notice: still one submit; one `scheduled` record answered `accepted`
a restarted process     a new runner over the same store, inside the window, with no notice on the board: its log
                        says the act was submitted, so nothing is sent (D-SA-1)
```
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import EntityKey
from scripted_seat import INVITE, OBSERVER, FakeClock, Link, ScriptedServer, until, welcome
from support import completion, run

from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import CognitionConfig
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.homes import SeatHomes
from mineworld_cognition.controller.scheduled import ScheduledAct
from mineworld_cognition.controller.seat import SeatRunner
from mineworld_cognition.gateway import Budget, ModelGateway, Router
from mineworld_cognition.memory.config import MemoryConfig

ALICE = EntityKey("alice")
P = 113_400
TEXT = "The 08:10 to the coast is cancelled."
ACT = ScheduledAct.model_validate(
    {
        "act": "publish-notice",
        "day": 1,
        "at": "07:30",
        "instant": P,
        "window_minutes": 60,
        "fields": {"text": TEXT, "topic": "rail", "valid_for_minutes": 240},
        "source": {"file": "decisions.yaml", "line": 4, "column": 9},
    }
)
NOTHING = json.dumps({"act": "nothing", "to": None, "words": "", "offer": None, "recalls": []})


class _Wall:
    def now(self) -> int:
        return 1_700_000_000


class _Nothing:
    """A model that is never needed: no trigger is raised, and it chooses nothing if asked."""

    async def complete(self, request: CompletionRequest) -> Completion:
        return completion(NOTHING)

    async def aclose(self) -> None:
        return None


def _runner(tmp_path: Path, server: ScriptedServer) -> SeatRunner:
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
        }
    )
    budget = Budget.of(BudgetPolicy(), MemoryLedger(), _Wall())
    clock = FakeClock()
    return SeatRunner(
        config,
        LmSeat(key=ALICE, memory=None, scheduled=(ACT,)),
        router=Router({"social": ModelGateway(_Nothing(), budget)}, budget),
        connector=server,
        invite=Invite(INVITE),
        nickname="cognition",
        store_dir=tmp_path / "store",
        homes=SeatHomes(tmp_path / "store", MemoryConfig()),
        clock=clock.time,
        sleep=clock.sleep,
    )


def _observation(seq: int, at: int, *, acted_through: str | None, posted: bool) -> str:
    components: list[dict[str, Any]] = []
    if posted:
        notice = {
            "id": 1,
            "topic": "rail",
            "publisher": {"entity": OBSERVER, "entity_type": "person"},
            "body": {"text": TEXT},
            "issued_at": P,
            "valid_until": P + 240 * 60,
        }
        components.append(
            {
                "entity": OBSERVER,
                "component_type": "notice-board",
                "schema_version": 1,
                "payload": {"notices": [notice]},
            }
        )
    offer = {
        "action_type": "publish-notice",
        "target": None,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": False,
        },
    }
    me = {
        "id": OBSERVER,
        "entity_type": "person",
        "location": None,
        "tags": [],
        "components": components,
    }
    return json.dumps(
        {
            "t": "observation",
            "seq": seq,
            "revision": 1,
            "acted_through": acted_through,
            "observation": {
                "observer": OBSERVER,
                "at": at,
                "self_location": None,
                "entities": [me],
                "relations": [],
                "events": [],
                "affordances": [offer],
            },
        }
    )


def _submits(link: Link) -> list[dict[str, Any]]:
    return [frame for frame in link.sent if frame["t"] == "submit"]


def _scheduled(tmp_path: Path) -> list[dict[str, Any]]:
    path = tmp_path / "store" / "alice.decisions.jsonl"
    if not path.exists():
        return []
    lines = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line]
    return [line for line in lines if line.get("kind") == "scheduled"]


async def _settle(rounds: int = 300) -> None:
    for _ in range(rounds):
        await asyncio.sleep(0)


async def _stop(task: asyncio.Task[None]) -> None:
    task.cancel()
    await asyncio.gather(task, return_exceptions=True)


def test_a_delayed_observation_after_the_submit_sends_no_second_one(tmp_path: Path) -> None:
    async def scenario() -> list[dict[str, Any]]:
        link = Link(welcome(resume=1), _observation(1, P, acted_through=None, posted=False))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link)).run())
        await until(lambda: len(_submits(link)) == 1, "the scheduled submit")
        # Computed before the post was dispatched, delivered after the submit: no notice yet.
        link.say(_observation(2, P + 1, acted_through=None, posted=False))
        await _settle()
        assert len(_submits(link)) == 1, "a stale observation sends nothing while the act waits"
        token = _submits(link)[0]["token"]
        link.say(
            json.dumps(
                {
                    "t": "result",
                    "token": token,
                    "action_id": "5",
                    "result": {"accepted": {"events": ["9"]}},
                }
            )
        )
        await until(lambda: len(_scheduled(tmp_path)) == 1, "the scheduled record")
        link.say(_observation(3, P + 2, acted_through="5", posted=True))
        link.say(_observation(4, P + 900, acted_through="5", posted=True))
        await _settle()
        submits = _submits(link)
        await _stop(task)
        return submits

    (submit,) = run(scenario())
    assert submit["request"]["action_type"] == "publish-notice"
    assert submit["request"]["payload"]["payload"] == {
        "topic": "rail",
        "body": {"text": TEXT},
        "valid_for": 240 * 60,
    }
    (record,) = _scheduled(tmp_path)
    assert (record["answer"], record["instant"], record["at"]) == ("accepted", P, P)


def test_a_restarted_process_rebuilds_what_it_submitted_from_its_log(tmp_path: Path) -> None:
    async def first() -> None:
        link = Link(welcome(resume=1), _observation(1, P, acted_through=None, posted=False))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link)).run())
        await until(lambda: len(_submits(link)) == 1, "the scheduled submit")
        token = _submits(link)[0]["token"]
        rejected = {"rejected": {"system": {"code": "unknown-topic", "detail": None}}}
        link.say(json.dumps({"t": "result", "token": token, "action_id": "5", "result": rejected}))
        await until(lambda: len(_scheduled(tmp_path)) == 1, "the scheduled record")
        await _stop(task)

    async def second() -> int:
        # The world refused it: the board stays empty, and the act is final (Q-SA-3, D-SA-1).
        link = Link(welcome(resume=2), _observation(1, P + 900, acted_through=None, posted=False))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link)).run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(_observation(2, P + 1_800, acted_through=None, posted=False))
        await _settle()
        sent = len(_submits(link))
        await _stop(task)
        return sent

    run(first())
    (record,) = _scheduled(tmp_path)
    assert record["answer"] == "rejected:unknown-topic"
    assert run(second()) == 0, "the refused act is not sent again by a restarted process"


def test_with_the_log_gone_the_board_alone_keeps_an_accepted_act_from_a_second_post(
    tmp_path: Path,
) -> None:
    """Red team 807 N1: the board check as the only guard. An accepted act, then its decision log removed (lost or
    rotated away), then a restart inside the window: the notice on the seat's board says the act is done, so nothing
    is sent; and without the notice, it is sent again — so the board check alone decides."""

    async def first() -> None:
        link = Link(welcome(resume=1), _observation(1, P, acted_through=None, posted=False))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link)).run())
        await until(lambda: len(_submits(link)) == 1, "the scheduled submit")
        token = _submits(link)[0]["token"]
        accepted = {"accepted": {"events": ["9"]}}
        link.say(json.dumps({"t": "result", "token": token, "action_id": "5", "result": accepted}))
        await until(lambda: len(_scheduled(tmp_path)) == 1, "the scheduled record")
        await _stop(task)

    async def restarted(posted: bool) -> int:
        link = Link(welcome(resume=2), _observation(1, P + 900, acted_through=None, posted=posted))
        task = asyncio.create_task(_runner(tmp_path, ScriptedServer(link)).run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(_observation(2, P + 1_800, acted_through=None, posted=posted))
        await _settle()
        sent = len(_submits(link))
        await _stop(task)
        return sent

    run(first())
    for log in (tmp_path / "store").glob("alice.decisions.jsonl*"):
        log.unlink()
    assert run(restarted(posted=True)) == 0, "the board shows the act done"
    assert run(restarted(posted=False)) == 1, "with neither log nor notice, nothing else guards it"

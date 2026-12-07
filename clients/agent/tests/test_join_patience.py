"""A join waits on progress, not a fixed total (pr-ca13-streamed-backfill §7, C4).

A server welcomes a join at once and then streams the seat's `perceived` backfill before its first
observation (`PROTOCOL.md` §5.8). However long the history, its frames keep arriving: the join keeps its
seat while they do, and gives up only when nothing at all has arrived for `JOIN_PATIENCE`.

The server here is scripted, connection by connection, so that the backfill's pace is the test's: what
the real server sends is `server/tests/backfill.rs`'s. `JOIN_PATIENCE` is lowered so that "longer than the
patience" takes seconds, not minutes; the property is the same at 15 s.
"""

from __future__ import annotations

import asyncio
import json

import pytest
from mineworld_sdk.wire.frames import Invite
from mineworld_sdk.wire.ids import JsonValue
from support import run

import mineworld_agent.player as player_module
from mineworld_agent import JoinArgs, Player, PlayerConfig, PlayerRefusal

INVITE = "agent-join-patience-invite-5c1e9a"
OBSERVER = "101"
PATIENCE = 1.0


def _welcome() -> str:
    world: JsonValue = {
        "protocol": 2,
        "instance": "1a2b3c4d5e6f70819293a4b5c6d7e8f9",
        "at": 0,
        "time_scale": 1,
        "paused": False,
        "entities": 3,
        "systems": [],
        "seats": ["wanderer"],
        "clients": 1,
        "observations_dropped": 0,
        "events_dropped": 0,
        "faults": 0,
        "revision": 1,
    }
    return json.dumps(
        {
            "t": "welcome",
            "protocol": 2,
            "seat": "wanderer",
            "observer": OBSERVER,
            "nickname": "patient",
            "session": "1",
            "resume": "e" * 31 + "1",
            "hold_seconds": 30,
            "took_over": "none",
            "world": world,
        }
    )


def _perceived(through: int, events: int) -> str:
    """A backfill frame of `events` facts the observer took part in, ending at `through`."""
    first = through - events + 1
    return json.dumps(
        {
            "t": "perceived",
            "through": str(through),
            "events": [
                {
                    "id": str(event),
                    "at": 4,
                    "event_type": "spoke",
                    "subjects": ["5"],
                    "participants": ["5", OBSERVER],
                    "place": None,
                    "caused_by": "world_genesis",
                    "payload": {"event_type": "spoke", "schema_version": 1, "payload": {}},
                    "visibility": "participants",
                    "provenance": {"emitted_by": "conversation", "controller_decision": None},
                }
                for event in range(first, through + 1)
            ],
        }
    )


def _observation() -> str:
    return json.dumps(
        {
            "t": "observation",
            "seq": 1,
            "revision": 1,
            "acted_through": None,
            "observation": {
                "observer": OBSERVER,
                "at": 1,
                "self_location": None,
                "entities": [],
                "relations": [],
                "events": [],
                "affordances": [],
            },
        }
    )


class SlowBackfill:
    """One scripted socket: a welcome at once, then `frames` backfill frames `every` seconds apart, then
    the first observation. A `leave` is answered `closing { left }`."""

    def __init__(self, *, frames: int, every: float) -> None:
        self.inbound: asyncio.Queue[str] = asyncio.Queue()
        self.frames = frames
        self.every = every
        self.sent: list[str] = []
        self._pace: asyncio.Task[None] | None = None

    async def send(self, message: str, /) -> None:
        kind = json.loads(message)["t"]
        self.sent.append(kind)
        if kind == "join":
            self.inbound.put_nowait(_welcome())
            self._pace = asyncio.create_task(self._backfill())
        elif kind == "leave":
            self.inbound.put_nowait(json.dumps({"t": "closing", "reason": "left"}))

    async def _backfill(self) -> None:
        for frame in range(1, self.frames + 1):
            await asyncio.sleep(self.every)
            self.inbound.put_nowait(_perceived(through=frame * 10, events=10))
        self.inbound.put_nowait(_observation())

    async def recv(self) -> str:
        return await self.inbound.get()

    async def close(self) -> None:
        if self._pace is not None:
            self._pace.cancel()


def _join(link: SlowBackfill) -> float:
    """Joins through `link`; how many seconds the join took. Raises what the join raised."""

    async def scenario() -> float:
        async def connect() -> SlowBackfill:
            return link

        config = PlayerConfig(server="ws://127.0.0.1:1/ws")
        async with Player(config, Invite(INVITE), connector=lambda: connect) as player:
            started = asyncio.get_running_loop().time()
            await player.join(JoinArgs(seat="wanderer", nickname="patient"))
            return asyncio.get_running_loop().time() - started

    return run(scenario(), timeout_s=30)


def test_a_backfill_that_keeps_arriving_keeps_the_join_waiting(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # Eight frames 0.4 s apart: the observation comes 3.2 s after the welcome, three times the patience,
    # and the join never goes PATIENCE without a frame.
    monkeypatch.setattr(player_module, "JOIN_PATIENCE", PATIENCE)
    took = _join(SlowBackfill(frames=8, every=0.4))
    assert took > 3 * PATIENCE, f"the join returned after {took:.2f} s, before the backfill ended"


def test_silence_longer_than_the_patience_gives_up(monkeypatch: pytest.MonkeyPatch) -> None:
    # One frame, then nothing for longer than the patience: the join gives up its seat, as before.
    monkeypatch.setattr(player_module, "JOIN_PATIENCE", PATIENCE)
    with pytest.raises(PlayerRefusal) as refused:
        _join(SlowBackfill(frames=2, every=PATIENCE * 2))
    assert refused.value.code == "not_connected"

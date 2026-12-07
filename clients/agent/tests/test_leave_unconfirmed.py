"""`leave` says whether the world confirmed it, and an unconfirmed one keeps the seat's state (#709;
`pr-p6-unconfirmed-leave.md` AC-UL-4).

Against a real server holding a dropped seat 30 s: the first `leave` the SDK sends is made to go unanswered
(`SeatSession.leave` raises `TimeoutError`, as a `closing` that never comes within `LEAVE_PATIENCE` does). The tool
answers `confirmed: false` and keeps the state file, so joining the same seat again re-takes the held seat
(`took_over: "held"`) instead of being refused `seat_occupied`. The control case answers `confirmed: true` and
deletes the state file.
"""

from __future__ import annotations

import asyncio
from pathlib import Path

import pytest
from conftest import Start
from mineworld_sdk import session as sdk_session
from mineworld_sdk.wire.frames import ClosingReason, Invite
from mineworld_sdk.wire.ids import EntityKey
from realserver import INVITE, market_town
from support import run

from mineworld_agent import JoinArgs, LeaveArgs, Player, PlayerConfig
from mineworld_agent.handle import Handle
from mineworld_agent.models import PlayerRefusal
from mineworld_agent.state import StateDir

pytestmark = pytest.mark.real_server


@pytest.mark.parametrize("answered", [True, False], ids=["confirmed", "unconfirmed"])
def test_a_leave_says_whether_it_was_confirmed_and_keeps_a_held_seats_state(
    mineworld: Start, tmp_path: Path, monkeypatch: pytest.MonkeyPatch, answered: bool
) -> None:
    sent = {"leaves": 0}
    give_back = sdk_session.SeatSession.leave

    async def first_unanswered(self: sdk_session.SeatSession) -> ClosingReason:
        sent["leaves"] += 1
        if sent["leaves"] == 1:
            raise TimeoutError("no closing within LEAVE_PATIENCE (the test's)")
        return await give_back(self)

    if not answered:
        monkeypatch.setattr(sdk_session.SeatSession, "leave", first_unanswered)
    server = mineworld("market-town", *market_town("--hold", "30"))
    state = tmp_path / "state"

    async def play() -> tuple[bool, bool, str]:
        config = PlayerConfig(server=server.url, state_dir=state)
        async with Player(config, Invite(INVITE)) as player:
            joined = await player.join(JoinArgs(seat="visitor", nickname="agent"))
            left = await player.leave(LeaveArgs(handle=joined.handle))
            kept = StateDir(state).path(EntityKey("visitor")).exists()
            again = await player.join(JoinArgs(seat="visitor", nickname="agent"))
            return left.confirmed, kept, again.took_over

    confirmed, kept, took_over = run(play(), timeout_s=60)
    assert confirmed is answered
    if answered:
        assert not kept, "a confirmed give-back deletes the seat's state"
        assert took_over == "hosted", "given back, the seat was its controller's again"
    else:
        assert kept, "the state of a seat the world may still hold is kept (I-UL-2)"
        assert took_over == "held", "the kept resume re-took the held seat"


def _first_leave_unanswered(monkeypatch: pytest.MonkeyPatch) -> None:
    sent = {"leaves": 0}
    give_back = sdk_session.SeatSession.leave

    async def first_unanswered(self: sdk_session.SeatSession) -> ClosingReason:
        sent["leaves"] += 1
        if sent["leaves"] == 1:
            raise TimeoutError("no closing within LEAVE_PATIENCE (the test's)")
        return await give_back(self)

    monkeypatch.setattr(sdk_session.SeatSession, "leave", first_unanswered)


SAID = "the world did not confirm leaving seat visitor"


@pytest.mark.parametrize("path", ["idle_release", "join_timeout", "close"])
def test_every_path_that_gives_a_seat_back_says_an_unconfirmed_leave(
    mineworld: Start,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    path: str,
) -> None:
    # #715 review R1: the idle release, a join that saw no observation, and `Player.close` give a seat back too;
    # each unconfirmed one is said on standard error and counted, and the seat's state is kept (I-UL-1, I-UL-2).
    _first_leave_unanswered(monkeypatch)
    if path == "join_timeout":

        async def no_observation(self: Handle, patience: float) -> None:
            raise TimeoutError

        monkeypatch.setattr(Handle, "first_observation", no_observation)
    server = mineworld("market-town", *market_town("--hold", "30"))
    state = tmp_path / "state"
    idle_s = 1 if path == "idle_release" else 600

    async def play() -> int:
        config = PlayerConfig(server=server.url, state_dir=state, idle_release_s=idle_s)
        player = Player(config, Invite(INVITE))
        async with player:
            if path == "join_timeout":
                with pytest.raises(PlayerRefusal):
                    await player.join(JoinArgs(seat="visitor", nickname="agent"))
            else:
                await player.join(JoinArgs(seat="visitor", nickname="agent"))
                if path == "idle_release":
                    await asyncio.sleep(3)
                    assert player.unconfirmed_leaves == 1, "the idle release's leave was counted"
        return player.unconfirmed_leaves

    counted = run(play(), timeout_s=60)
    assert counted == 1
    assert SAID in capsys.readouterr().err
    assert StateDir(state).path(EntityKey("visitor")).exists(), "the held seat's state is kept"

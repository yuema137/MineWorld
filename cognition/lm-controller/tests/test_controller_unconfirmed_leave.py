"""An unconfirmed give-back at a handback (#709, `pr-p6-unconfirmed-leave.md` AC-UL-1, AC-UL-2).

A real server holds a dropped connection's seat for 30 s (`--hold`, PROTOCOL.md §4.2), longer than the runner's
`handback_s` (10). The first `leave` the SDK sends is made to go unanswered — `SeatSession.leave` raises
`TimeoutError` without sending, as a `closing` that never arrives within `LEAVE_PATIENCE` does — so the server holds
Alice for the runner. Before #709 the runner deleted its resume secret anyway, was refused `seat_occupied` at its
rejoin and slept `seat_retry_s` (60): its next consult came 70 s after the handback. Now it keeps the secret, re-takes
the held seat with it when `handback_s` ends, and counts `unconfirmed_leaves`. The control case leaves confirmed.
"""

from __future__ import annotations

import asyncio
import time
from pathlib import Path

import pytest
from mineworld_sdk import session as sdk_session
from mineworld_sdk.wire.frames import ClosingReason
from realserver import Server
from support import run
from test_controller_server import (
    _alice_id,  # pyright: ignore[reportPrivateUsage]
    _count,  # pyright: ignore[reportPrivateUsage]
    _decisions,  # pyright: ignore[reportPrivateUsage]
    _last_counters,  # pyright: ignore[reportPrivateUsage]
    _refuses,  # pyright: ignore[reportPrivateUsage]
    _say,  # pyright: ignore[reportPrivateUsage]
    _start,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _talk_available,  # pyright: ignore[reportPrivateUsage]
    _visitor,  # pyright: ignore[reportPrivateUsage]
    _walk_into_reach,  # pyright: ignore[reportPrivateUsage]
)

pytestmark = pytest.mark.real_binary

HOLD_S = 30
"""The server's default hold: longer than the handback, so a seat not given back is still held at the rejoin."""
HANDBACK_S = 10
SLACK_S = 5
"""What a rejoin may take past `handback_s`: a join and one consult, never the 60 s `seat_retry_s`."""


@pytest.mark.parametrize("confirmed", [True, False], ids=["confirmed", "unconfirmed"])
def test_after_a_handback_the_runner_is_back_within_the_handback_period(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, confirmed: bool
) -> None:
    sent = {"leaves": 0}
    give_back = sdk_session.SeatSession.leave

    async def first_unanswered(self: sdk_session.SeatSession) -> ClosingReason:
        sent["leaves"] += 1
        if sent["leaves"] == 1:
            raise TimeoutError("no closing within LEAVE_PATIENCE (the test's)")
        return await give_back(self)

    if not confirmed:
        monkeypatch.setattr(sdk_session.SeatSession, "leave", first_unanswered)
    server = Server(tmp_path / "save", hold=HOLD_S)
    store = tmp_path / "store"
    secret = store / "alice.resume"

    async def scenario() -> tuple[float, bool]:
        task = _start(server, store, _refuses, handback_s=HANDBACK_S)
        while not secret.exists():
            await asyncio.sleep(0.05)
        visitor = await _visitor(server.url)
        async with visitor:
            await _walk_into_reach(visitor)
            alice = _alice_id((await visitor.changed()).observation)
            await _talk_available(visitor, alice)
            await _say(visitor, alice, "Good morning.")
            deadline = time.monotonic() + 30
            while not any(r.record.outcome == "fell_back" for r in _decisions(store)):
                assert time.monotonic() < deadline, "a fallen-back consult"
                await asyncio.sleep(0.05)
            handed_back = time.monotonic()
            after = len(_decisions(store))
            await asyncio.sleep(0.5)
            kept = secret.exists()
            # The rejoined seat's first consult: the runner is back (it refuses again and hands back again).
            deadline = handed_back + HANDBACK_S + SLACK_S
            while len(_decisions(store)) <= after:
                assert time.monotonic() < deadline, (
                    f"no consult within {HANDBACK_S + SLACK_S} s of the handback: the rejoin waited "
                    f"(confirmed leave {confirmed}; outcomes {[r.record.outcome for r in _decisions(store)]})"
                )
                await asyncio.sleep(0.05)
            back_after = time.monotonic() - handed_back
        await _stop(task)
        return back_after, kept

    try:
        back_after, kept = run(scenario(), timeout_s=120)
    finally:
        server.stop()
    counters = _last_counters(store)
    assert back_after >= HANDBACK_S - 1, (
        f"back after {back_after:.1f} s, before the handback period ended"
    )
    if confirmed:
        assert not kept, "a confirmed give-back kills the secret, so it is deleted"
        assert _count(counters, "unconfirmed_leaves") == 0, counters
    else:
        assert kept, "the secret of a seat the server may still hold is kept (I-UL-2)"
        assert _count(counters, "unconfirmed_leaves") == 1, counters

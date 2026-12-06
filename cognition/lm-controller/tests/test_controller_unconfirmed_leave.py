"""An unconfirmed give-back at a handback (#709, `pr-p6-unconfirmed-leave.md` AC-UL-1, AC-UL-2).

A real server holds a dropped connection's seat for 30 s (`--hold`, PROTOCOL.md §4.2), longer than the runner's
`handback_s` (10). The first `leave`s the SDK sends are made to go unanswered — `SeatSession.leave` raises
`TimeoutError` without sending, as a `closing` that never arrives within `LEAVE_PATIENCE` does — so the server holds
Alice for the runner and her in-server controller cannot drive her.

- `confirmed`: the control. Her fallback drives during the handback, and the runner is back after it.
- `unconfirmed`: the first leave goes unanswered. The runner keeps its secret, re-takes the held seat after
  `handback_s` and gives it back once more (D1), so her fallback still drives — within two handback periods, never
  after `seat_retry_s` (before #709 the runner's next consult came 70 s after the handback).
- `unconfirmed twice`: the second leave goes unanswered too. The runner does not loop: it serves the seat again, and
  the next handback (its consult refuses again) leaves normally — the re-taken seat can still hand back.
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
    _latest,  # pyright: ignore[reportPrivateUsage]
    _refuses,  # pyright: ignore[reportPrivateUsage]
    _requests_by,  # pyright: ignore[reportPrivateUsage]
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
"""What a step may take past its handback period: a join, a pace of the fallback, one consult."""


async def _until(predicate: object, what: str, by: float) -> float:
    """Waits until `predicate()` holds, failing by name at the monotonic instant `by`; returns when it held."""
    assert callable(predicate)
    while not predicate():
        assert time.monotonic() < by, what
        await asyncio.sleep(0.05)
    return time.monotonic()


@pytest.mark.parametrize(
    "unanswered", [0, 1, 2], ids=["confirmed", "unconfirmed", "unconfirmed-twice"]
)
def test_after_a_handback_the_fallback_drives_and_the_runner_returns_on_time(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, unanswered: int
) -> None:
    sent = {"leaves": 0}
    give_back = sdk_session.SeatSession.leave

    async def first_unanswered(self: sdk_session.SeatSession) -> ClosingReason:
        sent["leaves"] += 1
        if sent["leaves"] <= unanswered:
            raise TimeoutError("no closing within LEAVE_PATIENCE (the test's)")
        return await give_back(self)

    monkeypatch.setattr(sdk_session.SeatSession, "leave", first_unanswered)
    server = Server(tmp_path / "save", hold=HOLD_S)
    store = tmp_path / "store"
    secret = store / "alice.resume"

    def fell_back() -> int:
        return sum(1 for r in _decisions(store) if r.record.outcome == "fell_back")

    async def scenario() -> dict[str, float]:
        task = _start(server, store, _refuses, handback_s=HANDBACK_S)
        await _until(secret.exists, "the runner joined", time.monotonic() + 30)
        seen: dict[str, float] = {}
        visitor = await _visitor(server.url)
        async with visitor:
            await _walk_into_reach(visitor)
            alice = _alice_id((await visitor.changed()).observation)
            await _talk_available(visitor, alice)
            await _say(visitor, alice, "Good morning.")
            handed_back = await _until(
                lambda: fell_back() >= 1, "a fallen-back consult", time.monotonic() + 30
            )
            marked = _latest(server.save)
            # The handback periods before the runner consults again: one; two when the first leave went
            # unanswered (held for one, then given back once more for a whole one, D1); one when both did (the
            # runner serves the re-taken seat at once, no loop).
            periods = 2 if unanswered == 1 else 1
            seen["periods"] = periods
            if unanswered < 2:
                # The fallback really drives: a request by Alice's in-server controller (the runner sends none
                # for a refused consult) within the handback periods it takes to give the seat back.
                drove = await _until(
                    lambda: _requests_by(server.save, alice, marked) > 0,
                    "a request by Alice's in-server controller during the handback",
                    handed_back + periods * HANDBACK_S + SLACK_S,
                )
                seen["drove"] = drove - handed_back
            back = await _until(
                lambda: fell_back() >= 2,
                "the runner's next consult after the handback",
                handed_back + periods * HANDBACK_S + 2 * SLACK_S,
            )
            seen["back"] = back - handed_back
            if unanswered == 2:
                # The re-taken seat hands back again: the third leave is answered and kills the secret.
                gone = await _until(
                    lambda: not secret.exists(),
                    "the re-taken seat's own handback",
                    back + SLACK_S,
                )
                seen["handed_back_again"] = gone - handed_back
        await _stop(task)
        return seen

    try:
        seen = run(scenario(), timeout_s=150)
    finally:
        server.stop()
    counters = _last_counters(store)
    assert _count(counters, "unconfirmed_leaves") == unanswered, (counters, seen)
    # The runner consults again only after the fallback had its whole period: never sooner (a re-taken seat that
    # was not given back once more would consult at once, about 11 s), never at `seat_retry_s`.
    assert seen["back"] >= seen["periods"] * HANDBACK_S - 1, (
        f"back before the handback period ended: {seen}"
    )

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
- `closing-dropped`: the first leave reaches the server (the seat is released and the fallback drives) but its
  `closing` is lost. The runner keeps its now-stale secret; its rejoin is refused `invalid_resume`, the SDK joins
  without it and is welcomed `hosted`, so the runner sends no second leave — one handback period, not two — and the
  rejoin's secret replaces the stale one (#715 review F3).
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


MODES = {
    "confirmed": (0, False),
    "unconfirmed": (1, False),
    "unconfirmed-twice": (2, False),
    "closing-dropped": (1, True),
}
"""(how many of the first `leave`s go unconfirmed, whether each was sent before its `closing` was lost)."""


@pytest.mark.parametrize("mode", list(MODES))
def test_after_a_handback_the_fallback_drives_and_the_runner_returns_on_time(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, mode: str
) -> None:
    unconfirmed, delivered = MODES[mode]
    sent = {"leaves": 0}
    give_back = sdk_session.SeatSession.leave

    async def leave(self: sdk_session.SeatSession) -> ClosingReason:
        sent["leaves"] += 1
        if sent["leaves"] > unconfirmed:
            return await give_back(self)
        if delivered:
            # The server read `leave` and released the seat; only its `closing` is lost on the way back.
            await give_back(self)
        raise TimeoutError("no closing within LEAVE_PATIENCE (the test's)")

    monkeypatch.setattr(sdk_session.SeatSession, "leave", leave)
    server = Server(tmp_path / "save", hold=HOLD_S)
    store = tmp_path / "store"
    secret = store / "alice.resume"

    def fell_back() -> int:
        return sum(1 for r in _decisions(store) if r.record.outcome == "fell_back")

    def secret_now() -> str | None:
        try:
            return secret.read_text(encoding="ascii")
        except OSError:
            return None

    # The handback periods before the runner consults again: one; two when the first leave went unanswered and the
    # seat was held (held for one, then given back once more for a whole one, D1); one when both did (served at
    # once, no loop) or when the leave did reach the server (only its closing lost: the handback happened).
    periods = 2 if mode == "unconfirmed" else 1

    t0 = time.monotonic()

    def mark(what: str) -> None:
        print(
            f"T755 {mode} {time.monotonic() - t0:7.3f} leaves={sent['leaves']} {what}", flush=True
        )

    async def lag() -> None:
        worst = 0.0
        while True:
            before = time.monotonic()
            await asyncio.sleep(0.05)
            late = time.monotonic() - before - 0.05
            worst = max(worst, late)
            if late > 0.2:
                mark(f"loop blocked {late:.3f}")

    real_connect = sdk_session.websocket_connect  # pyright: ignore[reportPrivateImportUsage]

    async def timed_connect(*args: object, **kwargs: object) -> object:
        began = time.monotonic()
        mark("ws open begins")
        try:
            opened = await real_connect(*args, **kwargs)  # type: ignore[misc]
        except BaseException as error:
            mark(f"ws open FAILED after {time.monotonic() - began:.3f}: {error!r}")
            raise
        mark(f"ws open took {time.monotonic() - began:.3f}")
        return opened

    monkeypatch.setattr(sdk_session, "websocket_connect", timed_connect)

    async def scenario() -> dict[str, object]:
        lagging = asyncio.create_task(lag())
        task = _start(server, store, _refuses, handback_s=HANDBACK_S)
        await _until(secret.exists, "the runner joined", time.monotonic() + 30)
        mark("joined")
        first_secret = secret_now()
        seen: dict[str, object] = {"periods": periods}
        mark("visitor connecting")
        visitor = await _visitor(server.url)
        mark("visitor joined")
        async with visitor:
            await _walk_into_reach(visitor)
            alice = _alice_id((await visitor.changed()).observation)
            await _talk_available(visitor, alice)
            await _say(visitor, alice, "Good morning.")
            mark("said")
            handed_back = await _until(
                lambda: fell_back() >= 1, "a fallen-back consult", time.monotonic() + 30
            )
            mark("handed back")
            marked = _latest(server.save)
            if mode != "unconfirmed-twice":
                # The fallback drives: a request by Alice while the runner has not consulted again. The runner sends
                # nothing for a refused consult, and its next consult would come first if it served the re-taken
                # seat instead of giving it back (#715 review F1).
                drove = await _until(
                    lambda: _requests_by(server.save, alice, marked) > 0,
                    "a request by Alice's in-server controller during the handback",
                    handed_back + periods * HANDBACK_S + SLACK_S,
                )
                seen["drove"] = drove - handed_back
                mark("fallback drove")
                seen["consults_when_it_drove"] = fell_back()
                # While the fallback drives, the seat was given back for good: no secret (#715 review F2).
                seen["secret_when_it_drove"] = secret.exists()
            back_by = handed_back + periods * HANDBACK_S + 2 * SLACK_S
            while fell_back() < 2:
                assert time.monotonic() < back_by, (
                    f"the runner's next consult after the handback ({seen})"
                )
                await asyncio.sleep(0.05)
            seen["back"] = time.monotonic() - handed_back
            mark("runner back")
            # The rejoin replaced or (at its own handback) deleted the stale secret: it never stays behind.
            seen["stale_secret_left"] = secret_now() == first_secret
            if mode == "unconfirmed-twice":
                # The re-taken seat hands back again: the third leave is answered and kills the secret.
                await _until(
                    lambda: not secret.exists(),
                    "the re-taken seat's own handback",
                    time.monotonic() + SLACK_S,
                )
        await _stop(task)
        lagging.cancel()
        mark("lag watch done")
        return seen

    try:
        seen = run(scenario(), timeout_s=150)
    except BaseException:
        mark("FAILED; server stderr follows")
        print(server.stderr()[-6000:], flush=True)
        raise
    finally:
        server.stop()
    counters = _last_counters(store)
    assert _count(counters, "unconfirmed_leaves") == unconfirmed, (counters, seen)
    back = seen["back"]
    assert isinstance(back, float)
    # The runner consults again only after the fallback's whole period, never sooner, never at `seat_retry_s`; and
    # never a period later than its mode allows (a needless second handback would idle the seat one more period).
    assert periods * HANDBACK_S - 1 <= back < (periods + 1) * HANDBACK_S - 1, seen
    if mode != "unconfirmed-twice":
        assert seen["consults_when_it_drove"] == 1, (
            f"the runner consulted before the fallback drove: {seen}"
        )
    if mode in ("confirmed", "unconfirmed"):
        # A confirmed give-back (the first, or the retry) deletes the secret (#715 review F2). After a dropped
        # closing the secret is kept (the runner cannot know the leave arrived) until the rejoin replaces it.
        assert seen["secret_when_it_drove"] is False, (
            f"a secret was left while the fallback drove: {seen}"
        )
    if mode == "closing-dropped":
        assert seen["stale_secret_left"] is False, (
            f"the stale secret was left after the rejoin: {seen}"
        )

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
from mineworld_sdk.wire.ids import EntityId
from realserver import Server
from support import run
from test_controller_server import (
    PATIENCE_S,
    _alice_id,  # pyright: ignore[reportPrivateUsage]
    _count,  # pyright: ignore[reportPrivateUsage]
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
from websockets.asyncio.client import ClientConnection

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest

pytestmark = pytest.mark.real_binary
HOLD_S = 30
"""The server's default hold: longer than the handback, so a seat not given back is still held at the rejoin."""
HANDBACK_S = 10
SEAT_RETRY_S = 60
"""The runner's default `seat_retry_s` (config.py): the wait the runner must never fall back to here."""
CLOCK_TICK_S = time.get_clock_info("monotonic").resolution
"""How early a measured gap may read: one tick of the monotonic clock (15.6 ms on Windows, 1 ns elsewhere)."""

# Timing (#755). The contract is about the runner's own steps, so the test measures those and bounds nothing else:
# it records when each `leave` was sent, when each of the runner's connections began to open, and when each consult
# called the model. Then:
# - before its next consult the runner sends exactly the leaves its mode needs: no needless extra handback period
#   (counted, not timed);
# - its first connection after each leave begins a whole `handback_s` later, never as late as `seat_retry_s`;
# - at that consult the fallback has driven, so it drove during the handback; for twice-unconfirmed it has not, as
#   the seat was never released (read from the save at the consult itself, not by a poll racing the rejoin);
# - at the serving rejoin a confirmed give-back has already deleted the secret.
# The first version bounded the world instead and failed on windows-2025 (#755): a fixed window from the handback,
# which a connection open stalled to its 10 s timeout overran (25.375 s against 25 s), and the next consult, which
# comes when the world raises a trigger (29.17 s against 29 s, run 47830976708; once more than 30 s after the rejoin,
# run 47840175050). So the next consult is made to come on the visitor's second line, said once the runner serves the
# seat again. Waits for what the world decides wait on the condition, for `PATIENCE_S` (the real-server tests'
# patience, `test_controller_server`, since S10 P6b; a test value, not a product contract), and fail by name.

MODES = {
    "confirmed": (0, False),
    "unconfirmed": (1, False),
    "unconfirmed-twice": (2, False),
    "closing-dropped": (1, True),
}
"""(how many of the first `leave`s go unconfirmed, whether each was sent before its `closing` was lost)."""

PERIODS = {"confirmed": 1, "unconfirmed": 2, "unconfirmed-twice": 2, "closing-dropped": 1}
"""The `leave`s the runner sends before its next consult, each followed by a rejoin. One for a give-back that is
confirmed, or that reached the server with only its `closing` lost. Two when the first went unanswered: the runner
re-takes the held seat and gives it back once more (D1). Two, not three, when the second went unanswered too: the
runner serves the re-taken seat, with no loop."""
WAITS = {"confirmed": 1, "unconfirmed": 2, "unconfirmed-twice": 1, "closing-dropped": 1}
"""How many of those leaves are followed by a whole handback period before the rejoin. All of them, except the
twice-unconfirmed second: the runner then serves the seat it re-took, and reconnects to it at once."""


async def _until(
    predicate: object, what: str, within: float = PATIENCE_S, detail: object = None
) -> None:
    """Waits until `predicate()` holds, failing by name, and with `detail()` when given, after `within` seconds."""
    assert callable(predicate)
    by = time.monotonic() + within
    while not predicate():
        assert time.monotonic() < by, f"{what}: {detail() if callable(detail) else ''}"
        await asyncio.sleep(0.05)


@pytest.mark.parametrize("mode", list(MODES))
def test_after_a_handback_the_fallback_drives_and_the_runner_returns_on_time(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, mode: str
) -> None:
    unconfirmed, delivered = MODES[mode]
    periods = PERIODS[mode]
    server = Server(tmp_path / "save", hold=HOLD_S)
    store = tmp_path / "store"
    secret = store / "alice.resume"
    steps: list[tuple[str, float, object]] = []
    """The runner's steps in the order they happened: (`leave`, when, None); (`open`, when it began, whether the
    secret existed then), for each of its connections; (`consult`, when, Alice's requests since the first consult),
    for each consult's model call, one per consult (`_refuses`). Ordered by happening, not by clock: Windows'
    monotonic clock ticks every 15.6 ms, and a leave and the open after it can read the same instant (#755)."""
    failed_opens: list[tuple[float, float, str]] = []
    visiting: list[bool] = []
    alice: list[EntityId] = []

    def of(kind: str) -> list[int]:
        return [index for index, step in enumerate(steps) if step[0] == kind]

    def after(index: int, kind: str) -> int | None:
        return next((later for later in of(kind) if later > index), None)

    give_back = sdk_session.SeatSession.leave
    connect = sdk_session.websocket_connect  # pyright: ignore[reportPrivateImportUsage]

    async def leave(self: sdk_session.SeatSession) -> ClosingReason:
        steps.append(("leave", time.monotonic(), None))
        if len(of("leave")) > unconfirmed:
            return await give_back(self)
        if delivered:
            # The server read `leave` and released the seat; only its `closing` is lost on the way back.
            await give_back(self)
        raise TimeoutError("no closing within LEAVE_PATIENCE (the test's)")

    async def timed_connect(url: str, **options: object) -> ClientConnection:
        began, existed = time.monotonic(), secret.exists()
        if not visiting:
            steps.append(("open", began, existed))
        try:
            opened = await connect(url, **options)  # pyright: ignore[reportArgumentType]
        except BaseException as error:
            failed_opens.append((began, time.monotonic(), repr(error)))
            raise
        return opened

    marked: list[int] = []

    def refuses(request: CompletionRequest) -> Completion | BackendFailure:
        # Read at the consult itself: the runner sends nothing for a refused consult, so a request by Alice since the
        # first consult is her in-server controller's, made while the seat was released (#715 review F1).
        if not marked:
            marked.append(_latest(server.save))
        driven = _requests_by(server.save, alice[0], marked[0]) if alice else 0
        steps.append(("consult", time.monotonic(), driven))
        return _refuses(request)

    monkeypatch.setattr(sdk_session.SeatSession, "leave", leave)
    monkeypatch.setattr(sdk_session, "websocket_connect", timed_connect)

    def secret_now() -> str | None:
        try:
            return secret.read_text(encoding="ascii")
        except OSError:
            return None

    def timeline() -> dict[str, object]:
        return {"steps": steps, "failed_opens": failed_opens}

    async def scenario() -> str | None:
        task = _start(server, store, refuses, handback_s=HANDBACK_S)
        await _until(secret.exists, "the runner joined")
        first_secret = secret_now()
        visiting.append(True)
        visitor = await _visitor(server.url)
        visiting.clear()
        async with visitor:
            await _walk_into_reach(visitor)
            alice.append(_alice_id((await visitor.changed()).observation))
            await _talk_available(visitor, alice[0])
            await _say(visitor, alice[0], "Good morning.")
            await _until(lambda: len(of("consult")) >= 1, "the first consult", detail=timeline)

            def served() -> bool:
                leaves = of("leave")
                return len(leaves) >= periods and after(leaves[periods - 1], "open") is not None

            # The handback: the mode's leaves, each followed by a rejoin, the last of which serves the seat. Bounded by
            # the runner's own periods, plus the patience for a join.
            await _until(
                served,
                "the runner serving the seat again",
                periods * HANDBACK_S + PATIENCE_S,
                timeline,
            )
            # The visitor speaks again: the runner's next consult comes on these words, not on whatever trigger the
            # world raises next (that took 9 s, and once more than 30 s, in the windows-2025 shard: #755).
            await _talk_available(visitor, alice[0])
            await _say(visitor, alice[0], "Are you back?")
            await _until(
                lambda: len(of("consult")) >= 2, "the consult on the second line", detail=timeline
            )
            if mode == "unconfirmed-twice":
                # The re-taken seat hands back again: the third leave is answered and kills the secret.
                await _until(
                    lambda: not secret.exists(), "the re-taken seat's own handback", detail=timeline
                )
            stale = secret_now() == first_secret
        await _stop(task)
        return "stale secret left" if stale else None

    try:
        stale = run(scenario(), timeout_s=180)
    finally:
        server.stop()
    seen = timeline()
    counters = _last_counters(store)
    assert _count(counters, "unconfirmed_leaves") == unconfirmed, (counters, seen)
    next_consult = of("consult")[1]
    driven = steps[next_consult][2]
    assert isinstance(driven, int), seen
    handback = [index for index in of("leave") if index < next_consult]
    assert len(handback) == periods, f"{periods} leave(s) before the next consult, no more: {seen}"
    # The runner's first connection after each leave (a rejoin refused `invalid_resume` opens a second at once).
    rejoins = [after(left, "open") for left in handback]
    for left, rejoin in list(zip(handback, rejoins, strict=True))[: WAITS[mode]]:
        assert rejoin is not None, seen
        # A whole handback period after the leave, and never at `seat_retry_s` (before #709: 70 s).
        assert HANDBACK_S - CLOCK_TICK_S <= steps[rejoin][1] - steps[left][1] < SEAT_RETRY_S, seen
    serving = rejoins[-1]
    assert serving is not None, seen
    if mode == "unconfirmed-twice":
        assert driven == 0, f"the held seat was never released, yet Alice was driven: {seen}"
    else:
        assert driven > 0, f"the fallback did not drive during the handback: {seen}"
    if mode in ("confirmed", "unconfirmed"):
        # A confirmed give-back (the first, or the retry) deletes the secret (#715 review F2). After a dropped
        # closing the secret is kept (the runner cannot know the leave arrived) until the rejoin replaces it.
        assert steps[serving][2] is False, f"a secret was left while the fallback drove: {seen}"
    if mode == "closing-dropped":
        assert stale is None, f"the stale secret was left after the rejoin: {seen}"

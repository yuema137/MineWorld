"""The per-seat circuit breaker (pr-s10-p6 §5.6, C8, AP6-6).

The breaker reads no clock: every test passes the wall second and the time scale. The cooldown is
`cooldown_world_s / time_scale` wall seconds, so 3 600 world seconds at scale 1 is 3 600 wall seconds and at scale
60 it is 60.

The last test runs the real `SeatRunner` over a fake server and a fake clock: how long it stays away from a seat it gave
back while its breaker is open (#759).
"""

from __future__ import annotations

import asyncio
from pathlib import Path

import pytest
from mineworld_sdk.wire.ids import JsonValue
from scripted_seat import (
    FakeClock,
    Link,
    ScriptedServer,
    observation,
    perceived,
    spoke,
    until,
    welcome,
)
from support import run
from test_controller_seat import REFUSING, ScriptedAnswers
from test_controller_seat import _cancel as cancel  # pyright: ignore[reportPrivateUsage]
from test_controller_seat import _runner as runner  # pyright: ignore[reportPrivateUsage]

from mineworld_cognition.controller.breaker import (
    BoundBreaker,
    BreakerOutcome,
    BreakerRegistry,
    BreakerState,
    CircuitBreaker,
)


def _breaker(
    name: str = "failure-rate", parameters: dict[str, JsonValue] | None = None
) -> CircuitBreaker:
    bound: BoundBreaker = BreakerRegistry.installed().bind(name, parameters or {}, "test")
    return bound.create()


def _feed(breaker: CircuitBreaker, outcomes: str, now: float = 0.0, scale: int = 1) -> BreakerState:
    """Each `f` is a failure and each other letter a success."""
    state = BreakerState(kind="closed")
    for letter in outcomes:
        outcome: BreakerOutcome = "failure" if letter == "f" else "success"
        state = breaker.observe(outcome, now, scale)
    return state


def test_below_the_minimum_of_consults_nothing_opens() -> None:
    breaker = _breaker()
    assert _feed(breaker, "f" * 9).kind == "closed"


def test_a_window_of_ten_with_three_failures_opens_and_with_two_does_not() -> None:
    assert _feed(_breaker(), "fffsssssss").kind == "open"  # 3 of 10: 30 % > 20 %
    assert _feed(_breaker(), "ffssssssss").kind == "closed"  # 2 of 10: 20 % is not > 20 %


def test_the_cooldown_is_world_seconds_over_the_time_scale() -> None:
    at_scale_one = _feed(_breaker(), "f" * 10, now=100.0, scale=1)
    at_scale_sixty = _feed(_breaker(), "f" * 10, now=100.0, scale=60)
    assert at_scale_one.until_wall_s == pytest.approx(100.0 + 3600.0)
    assert at_scale_sixty.until_wall_s == pytest.approx(100.0 + 60.0)


def test_half_open_with_a_success_closes_and_clears_the_window() -> None:
    breaker = _breaker(parameters={"cooldown_world_s": 60})
    _feed(breaker, "f" * 10, now=0.0, scale=1)
    assert breaker.state(30.0).kind == "open"
    assert breaker.state(61.0).kind == "half_open"
    assert breaker.observe("success", 61.0, 1).kind == "closed"
    assert breaker.state(62.0).kind == "closed"
    assert _feed(breaker, "f" * 9, now=62.0).kind == "closed"  # the window was cleared


def test_half_open_with_a_failure_opens_again_for_a_full_cooldown() -> None:
    breaker = _breaker(parameters={"cooldown_world_s": 60})
    _feed(breaker, "f" * 10, now=0.0, scale=1)
    reopened = breaker.observe("failure", 61.0, 1)
    assert reopened.kind == "open"
    assert reopened.until_wall_s == pytest.approx(61.0 + 60.0)


def test_never_is_always_closed() -> None:
    assert _feed(_breaker("never"), "f" * 50).kind == "closed"


HANDBACK_S = 10
"""`handback_s` of the runner's configuration in `test_controller_seat`."""
LEAVING_S = 3


class _SlowToLeave(Link):
    """Giving the seat back takes `LEAVING_S`, so the wait after it is shorter than the whole cooldown."""

    def __init__(self, clock: FakeClock, *frames: str) -> None:
        super().__init__(*frames)
        self._clock = clock

    async def send(self, message: str, /) -> None:
        await super().send(message)
        if self.sent[-1]["t"] == "leave":
            self._clock.now += LEAVING_S


class _Timed(ScriptedServer):
    """Notes the time of every attempt to connect."""

    def __init__(self, clock: FakeClock, *plans: Link) -> None:
        super().__init__(*plans)
        self._clock = clock
        self.at: list[float] = []

    async def __call__(self) -> Link:
        self.at.append(self._clock.now)
        return await super().__call__()


@pytest.mark.parametrize(
    ("cooldown", "time_scale", "away"),
    [
        # Until the cooldown ends, counted from when the breaker opened; then the same at twelve times speed.
        (90, 1, 90),
        (1080, 12, 90),
        # 7 s of the cooldown are left, or none: `handback_s` is longer.
        (HANDBACK_S, 1, LEAVING_S + HANDBACK_S),
        (4, 1, LEAVING_S + HANDBACK_S),
    ],
)
def test_a_seat_given_back_is_rejoined_at_the_later_of_the_cooldown_and_the_handback(
    tmp_path: Path, cooldown: int, time_scale: int, away: int
) -> None:
    async def scenario() -> list[float]:
        clock = FakeClock()
        joins = [welcome(resume=n, took_over="hosted", time_scale=time_scale) for n in (1, 2)]
        first = _SlowToLeave(clock, joins[0], observation(1))
        second = Link(joins[1], observation(2))
        server = _Timed(clock, first, second)
        # One failed consult opens the breaker, at the clock's start: only the leave and the runner's sleeps move it.
        breaker = {"window": 1, "min_consults": 1, "cooldown_world_s": cooldown}
        refusing = ScriptedAnswers(lambda request: REFUSING)
        task = asyncio.create_task(runner(tmp_path, server, clock, refusing, breaker=breaker).run())
        await until(lambda: "join" in first.kinds(), "the first join")
        first.say(perceived("2", spoke("2", speaker="5")))
        await until(lambda: len(second.joins()) == 1, "the rejoin")
        await cancel(task)
        return server.at

    joined, rejoined = run(scenario())
    assert rejoined - joined == away

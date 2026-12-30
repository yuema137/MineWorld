"""Whoever speaks second to a busy person is asked about too (`triggers.Pending`; pr-conversation-closings §15).

```text
both seats   two people speak to one listener: both lines are consulted, in the order heard
turn         a newer line of the same speaker replaces the older one and keeps its turn
bound        `speakers_waiting` lines wait; one more is never consulted, and is counted
too late     a line whose conversation ended, or whose speaker has spoken since, costs no call and is counted; the
             next line is asked about in the same step
accounted    every line has a decision or one `unasked` row naming it and the reason
restart      lockstep: the queue is saved, and the resumed seat decides as the uninterrupted one. Hosted: a line the
             store already held is not asked about again, as before
```
"""

from __future__ import annotations

import asyncio
import json
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.ids import EntityId, EventId
from scripted_seat import (
    OBSERVER,
    FakeClock,
    Link,
    ScriptedServer,
    observation,
    perceived,
    spoke,
    welcome,
)
from scripted_seat import until as wait_until
from support import run
from test_controller_seat import (
    ScriptedAnswers,
    _nothing,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
)
from test_lockstep_seat import NOTHING, answering, hello, serve, step
from test_speaking_hold import _ended  # pyright: ignore[reportPrivateUsage]

from mineworld_cognition.backend.model import BackendFailure
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.triggers import Pending

BOB = "5"
"""Whose conversation with the observer `_ended` ends."""


def _asked(tmp_path: Path) -> list[str]:
    path = tmp_path / "store" / "alice.decisions.jsonl"
    return [d.input.trigger.event for d in read_decisions(path)] if path.exists() else []


def _counters(tmp_path: Path) -> dict[str, Any]:
    path = tmp_path / "store" / "alice.decisions.jsonl"
    lines = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]
    return [line for line in lines if line["kind"] == "counters"][-1]


def _unasked(tmp_path: Path) -> list[tuple[str, str]]:
    path = tmp_path / "store" / "alice.decisions.jsonl"
    lines = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]
    return [(line["event"], line["reason"]) for line in lines if line["kind"] == "unasked"]


def _state(tmp_path: Path) -> dict[str, Any]:
    return json.loads((tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8"))


def _line(event: str, speaker: str) -> Trigger:
    return Trigger(
        event=EventId(event), kind="spoken_to", speaker=EntityId(speaker), words=f"line {event}"
    )


# ── What waits ────────────────────────────────────────────────────────────────────────────────────


def _taken(pending: Pending) -> list[str]:
    taken: list[str] = []
    while (waiting := pending.take_waiting()) is not None:
        taken.append(waiting.trigger.event)
    return taken


def test_a_newer_line_keeps_its_speakers_turn_and_one_past_the_bound_is_counted() -> None:
    pending = Pending(speakers_waiting=2)
    for event, speaker in (("1", "5"), ("2", "6"), ("3", "7"), ("4", "5")):
        pending.offer(_line(event, speaker), int(event), 0.0)
    assert _taken(pending) == ["4", "2"], "5's newest line has 5's turn; 7 found no place"
    assert pending.unasked["full"] == 1
    assert pending.superseded == 1, "line 1 alone: a line that waits is not lost"


def test_a_replaced_line_still_counts_as_one_that_waited() -> None:
    """Speaker 6 waits behind 5 and says something newer: that line must still be checked when its turn comes."""
    pending = Pending()
    for event, speaker in (("1", "5"), ("2", "6"), ("3", "6")):
        pending.offer(_line(event, speaker), int(event), 0.0)
    assert [(w.trigger.event, w.waited) for w in pending.held()] == [("1", False), ("3", True)]


def test_a_line_takes_the_place_of_another_kind_which_never_waits_behind_words() -> None:
    pending = Pending()
    feeling = Trigger(event=EventId("1"), kind="feeling", speaker=None, words="w")
    pending.offer(feeling, 1, 0.0)
    pending.offer(_line("2", "5"), 2, 0.0)
    pending.offer(_line("3", "6"), 3, 0.0)
    pending.offer(feeling, 4, 0.0)
    assert _taken(pending) == ["2", "3"]
    assert pending.superseded == 2


# ── Lockstep ──────────────────────────────────────────────────────────────────────────────────────


def _lockstep(tmp_path: Path, *frames: dict[str, Any]) -> ScriptedBackend:
    backend = ScriptedBackend(answering(NOTHING))
    status, _ = serve(tmp_path, [hello(), *frames, {"t": "bye"}], backend)
    assert status == 0
    return backend


def test_lockstep_asks_about_both_lines_in_the_order_heard(tmp_path: Path) -> None:
    both = step(100, spoke("2", speaker="6", at=100), spoke("3", speaker=BOB, at=100))
    backend = _lockstep(tmp_path, both, step(112), step(124))
    assert _asked(tmp_path) == ["2", "3"]
    assert backend.calls == 2
    assert _counters(tmp_path)["superseded_triggers"] == 0


def _gone(kind: str) -> dict[str, Any]:
    """Why Bob's line is not worth a call any more: he and I have parted, or he has turned to somebody else."""
    if kind == "ended":
        return _ended("9", 110)
    return spoke("9", speaker=BOB, listener="7", at=110)


@pytest.mark.parametrize("why", ["ended", "superseded"])
def test_lockstep_makes_no_call_for_a_line_whose_speaker_is_gone_and_asks_about_the_next(
    tmp_path: Path, why: str
) -> None:
    lines = [spoke("2", speaker="6"), spoke("3", speaker=BOB), spoke("4", speaker="8")]
    backend = _lockstep(tmp_path, step(100, *lines), step(112, _gone(why)))
    assert _asked(tmp_path) == ["2", "4"]
    assert backend.calls == 2
    counters = _counters(tmp_path)
    lost = {key: n for key, n in counters.items() if key.startswith("unasked_") and n}
    assert lost == {f"unasked_{why}": 1}
    assert _unasked(tmp_path) == [("3", why)]


def test_lockstep_asks_about_the_next_line_in_the_step_that_drops_a_held_one(
    tmp_path: Path,
) -> None:
    """Bob is still speaking when he and I part, so his line is held and then dropped; 8's is asked about at once."""
    held = spoke("2", speaker=BOB, at=100)
    held["payload"]["schema_version"] = 2
    held["payload"]["payload"]["until"] = 112
    _lockstep(
        tmp_path, step(100, held, spoke("3", speaker="8", at=100)), step(112, _ended("9", 110))
    )
    assert _asked(tmp_path) == ["3"]
    assert _counters(tmp_path)["dropped_held"] == 1
    assert _unasked(tmp_path) == [("2", "ended")]


def test_every_line_has_a_decision_or_one_row_that_says_why_not(tmp_path: Path) -> None:
    """Bob says the same thing over and over in one talk, and 6 speaks twice before her turn: the v2.3 report could not
    tell such lines from lost ones."""
    lines = [
        spoke(str(n), speaker=BOB, utterance="Good night.", at=100 + 12 * n) for n in range(2, 9)
    ]
    burst = [spoke("9", speaker=BOB, utterance="Hello?", at=220)]
    burst += [spoke(str(n), speaker="6", at=220) for n in (10, 11)]
    steps = [step(line["at"], line) for line in lines]
    _lockstep(tmp_path, *steps, step(220, *burst), step(232))
    rows = _unasked(tmp_path)
    assert ("10", "newer") in rows
    assert ("8", "repeat") in rows
    assert sorted([*_asked(tmp_path), *(event for event, _ in rows)], key=int) == [
        str(n) for n in range(2, 12)
    ]


def test_lockstep_counts_the_lines_past_the_default_bound(tmp_path: Path) -> None:
    lines = [spoke(str(n), speaker=str(n + 10)) for n in range(2, 8)]
    _lockstep(tmp_path, step(100, *lines), *(step(100 + 12 * n) for n in range(1, 7)))
    assert _asked(tmp_path) == ["2", "3", "4", "5"]
    assert _counters(tmp_path)["unasked_full"] == 2
    assert _unasked(tmp_path) == [("6", "full"), ("7", "full")]


@pytest.mark.parametrize("ended", [False, True])
def test_a_resumed_lockstep_seat_decides_as_the_uninterrupted_one(
    tmp_path: Path, ended: bool
) -> None:
    """The run stops once with three lines waiting before a consult the model could not answer (`fatal`: the instant is
    stepped again), and once with two still waiting. That a line `waited` is saved too: Bob's is not asked about
    when he has left meanwhile."""
    first = step(100, spoke("2", speaker="6"), spoke("3", speaker=BOB), spoke("4", speaker="8"))
    after = step(112, _ended("9", 110)) if ended else step(112)
    whole, stopped = tmp_path / "whole", tmp_path / "stopped"
    whole.mkdir()
    stopped.mkdir()
    _lockstep(whole, first, after, step(124))

    down = ScriptedBackend(lambda _: BackendFailure(reason="timeout"))
    assert serve(stopped, [hello(), first], down)[0] == 1
    assert [line[0]["event"] for line in _state(stopped)["behind"]] == ["3", "4"]
    _lockstep(stopped, first)
    assert _state(stopped)["pending_waited"] is True
    _lockstep(stopped, after, step(124))
    assert _asked(stopped) == _asked(whole) == (["2", "4"] if ended else ["2", "3", "4"])


def test_the_state_file_of_a_seat_nobody_else_spoke_to_is_unchanged(tmp_path: Path) -> None:
    _lockstep(tmp_path, step(100, spoke("2", speaker=BOB)))
    assert not {"behind", "pending_waited"} & set(_state(tmp_path))


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


async def _settle() -> None:
    for _ in range(300):
        await asyncio.sleep(0)


def _hosted(
    tmp_path: Path, *meanwhile: dict[str, Any], stop: bool = False, sets_out_at: str | None = None
) -> ScriptedAnswers:
    """Line 2 (speaker 6) is being consulted when `meanwhile` arrives, one batch per fact; then the model answers,
    unless the process is stopped first."""
    backend = _Gated()

    async def scenario() -> None:
        link = Link(welcome(resume=1), observation(1))
        runner = _runner(tmp_path, ScriptedServer(link), FakeClock(), backend)
        task = asyncio.create_task(runner.run())
        await wait_until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", spoke("2", speaker="6")))
        await wait_until(lambda: len(backend.requests) == 1, "line 2 is asked about")
        for fact in meanwhile:
            link.say(perceived(fact["id"], fact))
        await _settle()
        if (
            sets_out_at is not None
        ):  # what an accepted walk or sleep leaves behind (`hold.MovedOn.acted`)
            runner._moved_on.after = EventId(sets_out_at)  # pyright: ignore[reportPrivateUsage]
        if not stop:
            backend.gate.set()
            await _settle()
        task.cancel()
        await asyncio.gather(task, return_exceptions=True)

    run(scenario())
    return backend


class _Gated(ScriptedAnswers):
    def __init__(self) -> None:
        self.gate = asyncio.Event()
        super().__init__(_nothing, self.gate)


def test_hosted_asks_about_everyone_who_spoke_while_it_was_busy(tmp_path: Path) -> None:
    _hosted(tmp_path, spoke("3", speaker=BOB), spoke("4", speaker="8"))
    assert _asked(tmp_path) == ["2", "3", "4"]


def test_hosted_abandons_a_consult_on_older_words_but_serves_whoever_waited_first(
    tmp_path: Path,
) -> None:
    _hosted(tmp_path, spoke("3", speaker=BOB), spoke("4", speaker="6"))
    assert _asked(tmp_path) == ["3", "4"]
    assert _counters(tmp_path)["preempted_consults"] == 1
    assert _unasked(tmp_path) == [("2", "preempted")]


def test_an_abandoned_consult_on_an_arrival_is_counted_but_is_no_line_to_account_for() -> None:
    told: list[tuple[Trigger, str]] = []
    arrived = Trigger(event=EventId("2"), kind="arrived", speaker=EntityId("6"), words="")

    async def scenario() -> Pending:
        pending = Pending(unanswered=lambda line, reason: told.append((line, reason)))
        consult = asyncio.ensure_future(pending.unless_preempted(asyncio.sleep(5), arrived))
        await _settle()
        pending.offer(_line("3", "6"), 3, 0.0)
        assert await consult is None
        return pending

    assert run(scenario()).preempted == 1
    assert told == []


def test_hosted_makes_no_call_for_a_line_heard_before_i_set_out(tmp_path: Path) -> None:
    lines = [spoke("3", speaker=BOB), spoke("4", speaker="8")]
    backend = _hosted(tmp_path, *lines, sets_out_at="3")
    assert _asked(tmp_path) == ["2", "4"]
    assert len(backend.requests) == 2
    assert _unasked(tmp_path) == [("3", "moved-on")]


@pytest.mark.parametrize("gone", [lambda: _gone("ended"), lambda: _gone("superseded")])
def test_hosted_makes_no_call_for_a_line_whose_speaker_is_gone(
    tmp_path: Path, gone: Callable[[], dict[str, Any]]
) -> None:
    backend = _hosted(tmp_path, spoke("3", speaker=BOB), spoke("4", speaker="8"), gone())
    assert _asked(tmp_path) == ["2", "4"]
    assert len(backend.requests) == 2
    counters = _counters(tmp_path)
    assert counters["unasked_ended"] + counters["unasked_superseded"] == 1


def test_a_restarted_hosted_seat_does_not_ask_about_lines_its_store_already_held(
    tmp_path: Path,
) -> None:
    lines = [spoke("3", speaker=BOB), spoke("4", speaker="8")]
    _hosted(tmp_path, *lines, stop=True)
    assert _asked(tmp_path) == []

    async def restarted() -> None:
        link = Link(welcome(resume=2), observation(1))
        runner = _runner(tmp_path, ScriptedServer(link), FakeClock(), ScriptedAnswers(_nothing))
        task = asyncio.create_task(runner.run())
        await wait_until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("4", spoke("2", speaker="6"), *lines))
        link.say(perceived("5", spoke("5", speaker=OBSERVER, listener="6")))
        link.say(perceived("6", spoke("6", speaker=BOB)))
        await wait_until(lambda: bool(_asked(tmp_path)), "the new line's consult")
        await _settle()
        task.cancel()
        await asyncio.gather(task, return_exceptions=True)

    run(restarted())
    assert _asked(tmp_path) == ["6"]

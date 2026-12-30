"""An act held to the end of my line, in the two seats (`held_act`, `ARC-420`).

The world here is a quay with Bob on it. Its boats belong to a pack that only this test knows: `moor` is refused `busy` to
whoever is speaking, as `sleep` is in the bundled packs.

```text
lockstep   sent at the first step after the line, however late, though no observation ever shows me speaking; never twice,
           also after a stop; the model is not asked in that step, and a line I heard in it stays unanswered
hosted     sent at the first observation after the line; what I do or what happens to me meanwhile ends it; a lost
           connection, a restart and a stop between taking it out and sending it
```
"""

from __future__ import annotations

import asyncio
import json
import shutil
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
import test_lockstep_seat
from mineworld_sdk.reconnect import NotConnected
from mineworld_sdk.resuming import ResumingSeat
from mineworld_sdk.wire.contract import ActionRequest, Observation
from mineworld_sdk.wire.ids import EventId
from scripted_seat import (
    OBSERVER,
    FakeClock,
    Link,
    ScriptedServer,
    perceived,
    spoke,
    until,
    welcome,
)
from support import run
from test_lockstep_seat import FakeRun, hello, serve
from test_speaking_hold import (
    BOB,
    _counters,  # pyright: ignore[reportPrivateUsage]
    _observation,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _submits,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)
from test_words_and_act_seats import (
    _decisions,  # pyright: ignore[reportPrivateUsage]
    _ends,  # pyright: ignore[reportPrivateUsage]
    _prompt,  # pyright: ignore[reportPrivateUsage]
    _Turns,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import ModelBackend
from mineworld_cognition.controller.held_act import ELSEWHERE, SOMETHING_ELSE, TOO_LATE, HeldActs
from mineworld_cognition.controller.log import replay_log
from mineworld_cognition.controller.scheduled import ScheduledAct
from mineworld_cognition.controller.seat import SeatRunner
from mineworld_cognition.record import RecordingBackend

ON: dict[str, object] = {"words_with_act": True, "acts_after_words": ["moor", "go-ashore"]}
BYE = {"talk": "say", "to": "Bob", "words": "Good night, Bob."}
SILENT = {"talk": "none", "to": None, "words": ""}
NOTHING = {"act": "nothing", "offer": None}
MOOR = {"act": "attempt", "offer": 1}
BREAD = {"act": "attempt", "offer": 2}


def _said(words: dict[str, Any], act: dict[str, Any]) -> str:
    return json.dumps(words | act | {"recalls": []})


BOTH, QUIET = _said(BYE, MOOR), _said(SILENT, NOTHING)


def _quay(
    at: int,
    *,
    place: str | None = None,
    open_now: bool = True,
    why: str = "precondition_failed",
    more: tuple[dict[str, Any], ...] = (),
) -> dict[str, Any]:
    """Bob beside me, my boat to moor and bread for sale. Nothing here ever says that I am speaking."""
    seen = _observation(at, speaking_until=None)
    talk = seen["affordances"][0]
    bread = {**talk, "action_type": "purchase", "target": None, "payload": {"item": "bread"}}
    moor = {**bread, "action_type": "moor", "payload": {"berth": "north"}}
    if not open_now:
        moor = {key: value for key, value in moor.items() if key != "payload"}
        moor |= {"available": False, "unavailable_reason": why}
    if place is not None:
        seen["self_location"]["place"]["entity"] = place
    return seen | {"affordances": [talk, moor, bread, *({**bread, **each} for each in more)]}


def _mine(event: str, *, at: int, ends: int) -> dict[str, Any]:
    fact = spoke(event, speaker=OBSERVER, listener=BOB, utterance="Good night, Bob.", at=at)
    fact["payload"]["schema_version"] = 2
    fact["payload"]["payload"]["until"] = ends
    return fact


def _line(event: str, *, at: int) -> dict[str, Any]:
    """Bob's words to me, never the same twice: what is repeated at the end of a talk is not asked about."""
    return spoke(event, speaker=BOB, utterance=f"The tide turns at {event}.", at=at)


def _log(root: Path) -> list[dict[str, Any]]:
    text = (root / "store" / "alice.decisions.jsonl").read_text(encoding="utf-8")
    return [line for line in map(json.loads, text.splitlines()) if line["kind"] == "held-act"]


# ── Lockstep ──────────────────────────────────────────────────────────────────────────────────────


class _Quay(FakeRun):
    """The run's side. A line lasts `lasts` seconds from the step it is said in; `moor` is refused `busy` until the line
    is over, and `shut` for ever."""

    lasts = 8
    shut = False
    refuses: tuple[str, ...] = ()

    def __init__(self, frames: list[dict[str, Any]], **_given: object) -> None:
        super().__init__(frames)
        self._at: int = 0
        self._ends: int = 0
        self._facts = 100

    async def read(self) -> str | None:
        line = await super().read()
        frame: dict[str, Any] = json.loads(line) if line else {}
        self._at = int(frame.get("at", self._at))
        return line

    def write(self, line: str) -> None:
        frame = json.loads(line)
        kind = frame["request"]["action_type"] if frame["t"] == "submit" else None
        waits = kind in ("moor", "walk-to") and (self.shut or self._at < self._ends)
        busy = waits or kind in self.refuses
        self._facts += 1
        event = str(self._facts)
        self._result = {"rejected": "busy"} if busy else {"accepted": {"events": [event]}}
        super().write(line)
        if kind == "talk":
            self._ends = self._at + self.lasts
            fact = _mine(event, at=self._at, ends=self._ends)
            answer = json.loads(self._to_send.popleft())
            self._to_send.appendleft(json.dumps(answer | {"perceived": [fact], "through": event}))

    def sent(self) -> list[str]:
        return [f["request"]["action_type"] for f in self.received if f["t"] == "submit"]


@pytest.fixture
def quay(monkeypatch: pytest.MonkeyPatch) -> type[_Quay]:
    class Here(_Quay):
        pass

    monkeypatch.setattr(test_lockstep_seat, "FakeRun", Here)
    return Here


def _step(at: int, *facts: dict[str, Any], **seen: Any) -> dict[str, Any]:  # noqa: ANN401
    return {
        "t": "step",
        "seat": "alice",
        "at": at,
        "observation": _quay(at, **seen),
        "perceived": list(facts),
        "through": facts[-1]["id"] if facts else None,
    }


FIRST = _step(30, _line("2", at=30))
ENDING = {"t": "bye"}


@pytest.mark.usefixtures("quay")
@pytest.mark.parametrize("later", [38, 60, 930])
def test_lockstep_the_act_goes_at_the_first_step_after_the_line(tmp_path: Path, later: int) -> None:
    cassette = tmp_path / "cassette.jsonl"
    backend = RecordingBackend(_Turns(BOTH, QUIET), cassette, binding="local", model="fake-model")
    frames = [hello(), FIRST, _step(37), _step(later), _step(later + 30), ENDING]
    status, fake = serve(tmp_path, frames, backend, controller=ON)
    assert isinstance(fake, _Quay)
    assert (status, fake.sent()) == (0, ["talk", "moor", "moor"])
    assert fake.kinds() == ["ready", "submit", "submit", "done", "done", "submit", "done", "done"]
    (record,) = _decisions(tmp_path)
    assert _ends(record) == {"words": "accepted", "act": "held"}
    assert record.answers == ("accepted", "rejected")
    ((became, at, consult),) = [(r["became"], r["at"], r["consult"]) for r in _log(tmp_path)]
    assert (became, at, consult) == ("accepted", later, record.consult)
    report = run(replay_log(tmp_path / "store" / "alice.decisions.jsonl", cassette))
    assert (report.checked, report.mismatches) == (1, ())


@pytest.mark.usefixtures("quay")
def test_lockstep_in_the_step_it_is_done_the_model_is_asked_nothing(tmp_path: Path) -> None:
    """Bob speaks to me in that very step. The page of the step is from before I moored, so it is not shown; and since I
    then left the conversation, his line is not answered later either."""
    model = _Turns(BOTH, _said(BYE, NOTHING))
    frames = [hello(), FIRST, _step(60, _line("150", at=59)), _step(90), ENDING]
    _status, fake = serve(tmp_path, frames, model, controller=ON)
    assert isinstance(fake, _Quay)
    assert (fake.sent(), len(model.requests)) == (["talk", "moor", "moor"], 1)
    assert _counters(tmp_path)["unasked_moved_on"] == 1


@pytest.mark.usefixtures("quay")
def test_lockstep_an_act_that_ends_no_talk_leaves_the_line_to_the_next_step(tmp_path: Path) -> None:
    model = _Turns(BOTH, QUIET)
    frames = [hello(), FIRST, _step(60, _line("150", at=59)), _step(90), ENDING]
    named: dict[str, object] = {"acts_after_words": ["go-ashore"]}
    _status, fake = serve(tmp_path, frames, model, controller=ON | named)
    assert isinstance(fake, _Quay)
    assert fake.sent() == ["talk", "moor", "moor"]
    assert len(model.requests) == 2


@pytest.mark.parametrize(
    ("then", "shut", "why"),
    [
        pytest.param({}, True, "busy", id="refused again"),
        pytest.param({"open_now": False}, False, "it was no longer possible", id="not open"),
        pytest.param({"place": "71"}, False, "I was somewhere else by then", id="elsewhere"),
    ],
)
def test_lockstep_a_lapse_is_told_once_and_never_before(
    tmp_path: Path, quay: type[_Quay], then: dict[str, Any], shut: bool, why: str
) -> None:
    quay.shut = shut
    model = _Turns(BOTH, QUIET)
    lines = [_line(str(n), at=at) for n, at in ((150, 34), (151, 60), (152, 90))]
    frames = [
        hello(),
        FIRST,
        _step(34, lines[0]),
        _step(60, lines[1], **then),
        _step(90, lines[2], **then),
        ENDING,
    ]
    serve(tmp_path, frames, model, controller=ON)
    pages = [_prompt(request) for request in model.requests]
    told = f'Day 1 00:00: What I chose to do ("moor") did not happen: {why}.'
    assert [told in page for page in pages] == [False, False, True, False]
    assert not any("did not happen" in page for page in pages[:2]), "it still waits"
    (over,) = _log(tmp_path)
    assert over["became"] == ("rejected:busy" if shut else "lapsed") and over["reason"] == why


@pytest.mark.usefixtures("quay")
@pytest.mark.parametrize("act", [BREAD, NOTHING], ids=["bread", "nothing"])
def test_lockstep_what_i_do_before_the_line_ends_takes_its_place(
    tmp_path: Path, act: dict[str, Any]
) -> None:
    model = _Turns(BOTH, _said(SILENT, act), QUIET)
    frames = [hello(), FIRST, _step(34, _line("150", at=34)), _step(60), ENDING]
    _status, fake = serve(tmp_path, frames, model, controller=ON)
    assert isinstance(fake, _Quay)
    last = "purchase" if act is BREAD else "moor"
    assert fake.sent() == ["talk", "moor", last], "choosing nothing changes nothing"


NOTICE = {
    "act": "publish-notice",
    "at": "00:01",
    "day": 1,
    "instant": 60,
    "window_minutes": 15,
    "fields": {"topic": "tides", "text": "High water at noon.", "valid_for_minutes": 60},
    "source": {"file": "decisions.yaml", "line": 1, "column": 1},
}
BOARD: dict[str, Any] = {"action_type": "publish-notice"}
ISLAND = {"place": {"entity": "71", "entity_type": "place"}, "local": None, "facing": None}
ROW: dict[str, Any] = {"action_type": "walk-to", "payload": {"to": {"place": ISLAND}}}


@pytest.mark.usefixtures("quay")
def test_lockstep_once_handed_back_nobody_does_it_twice(tmp_path: Path) -> None:
    """The rule Controller acts for me from then on. What I had decided is over."""
    model = _Turns(BOTH, "I would rather not say.")
    frames = [hello(), FIRST, _step(34, _line("150", at=34)), _step(60), _step(90), ENDING]
    _status, fake = serve(tmp_path, frames, model, controller=ON)
    assert isinstance(fake, _Quay)
    assert [f["handback"] is None for f in fake.received if f["t"] == "done"][:2] == [True, False]
    assert fake.sent() == ["talk", "moor"]
    ((became, at),) = [(r["became"], r["at"]) for r in _log(tmp_path)]
    assert (became, at) == ("lapsed", 34)


@pytest.mark.usefixtures("quay")
def test_lockstep_a_held_walk_is_a_walk_i_expect_the_end_of(tmp_path: Path) -> None:
    walk = {"act": "attempt", "offer": 3}
    frames = [hello(), _step(30, _line("2", at=30), more=(ROW,)), _step(60, more=(ROW,)), ENDING]
    _status, fake = serve(tmp_path, frames, _Turns(_said(BYE, walk), QUIET), controller=ON)
    assert isinstance(fake, _Quay)
    assert fake.sent() == ["talk", "walk-to", "walk-to"]
    state = json.loads((tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8"))
    assert state["daily"]["walk_to"] == "71"


@pytest.mark.parametrize("refused", [False, True], ids=["accepted", "refused"])
def test_lockstep_a_scheduled_act_of_the_same_step_takes_its_place(
    tmp_path: Path, quay: type[_Quay], refused: bool
) -> None:
    """Whether the world took the notice or not: the person did something else first."""
    quay.refuses = ("publish-notice",) if refused else ()
    frames = [hello(), FIRST, _step(60, more=(BOARD,)), _step(90), ENDING]
    model, acts = _Turns(BOTH, QUIET), (ScheduledAct.model_validate(NOTICE),)
    _status, fake = serve(tmp_path, frames, model, controller=ON, scheduled=acts)
    assert isinstance(fake, _Quay)
    assert fake.sent() == ["talk", "moor", "publish-notice"]
    (over,) = _log(tmp_path)
    assert (over["became"], over["reason"], over["at"]) == ("lapsed", SOMETHING_ELSE, 60)


@pytest.mark.usefixtures("quay")
def test_lockstep_stopped_while_it_is_held_it_is_done_once(tmp_path: Path) -> None:
    serve(tmp_path, [hello(), FIRST, ENDING], _Turns(BOTH, QUIET), controller=ON)
    state = json.loads((tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8"))
    assert state["held_act"]["until"] == 38
    since = hello() | {"since": {"alice": "102"}}
    model = _Turns(QUIET)
    frames = [since, FIRST, _step(60), _step(90), ENDING]
    status, fake = serve(tmp_path, frames, model, controller=ON)
    assert isinstance(fake, _Quay)
    assert (status, fake.sent(), model.requests) == (0, ["moor"], [])
    state = json.loads((tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8"))
    assert "held_act" not in state


@pytest.mark.usefixtures("quay")
def test_a_kind_this_world_never_offers_is_named_at_the_end(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    serve(tmp_path, [hello(), FIRST, ENDING], _Turns(QUIET), controller=ON)
    assert "acts_after_words names go-ashore, which the world did not offer" in (
        capsys.readouterr().err
    )
    assert _counters(tmp_path)["never_offered"] == ["go-ashore"]
    (tmp_path / "plain").mkdir()
    serve(tmp_path / "plain", [hello(), FIRST, ENDING], _Turns(QUIET))
    assert "never_offered" not in _counters(tmp_path / "plain"), "a world without beds is sound"


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


class _Hosted:
    """The real `SeatRunner` on a scripted quay, whose lines last to `ends`."""

    ends = 40
    sees_at_once = False
    """The offers of the moment after my words reach me before the answer to them."""
    scheduled: tuple[ScheduledAct, ...] = ()

    def __init__(self, root: Path, *answers: str) -> None:
        self.root = root
        self.model = _Turns(*answers)
        self.answering: ModelBackend = self.model
        self.link = Link(_welcome_at_scale(12), self.frame(1, 30))
        self.server = ScriptedServer(self.link)
        self.sent: list[str] = []
        self.refuses: Callable[[str], bool] = lambda kind: kind == "moor" and len(self.sent) == 2
        self._events = 100

    def frame(self, seq: int, at: int, **seen: Any) -> str:  # noqa: ANN401
        acted = str(6 + len(self.sent)) if seq > 1 and self.sent else None
        frame = {"t": "observation", "seq": seq, "revision": 1, "acted_through": acted}
        return json.dumps(frame | {"observation": _quay(at, **seen)})

    async def plays(self, then: Callable[[], Any], **controller: Any) -> None:  # noqa: ANN401
        given: dict[str, Any] = ON | controller
        runner = _runner(
            self.root, self.server, self.answering, FakeClock(), None, self.scheduled, **given
        )
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in self.link.kinds(), "the join")
        await then()
        await _settle()
        await _stop(task)

    async def says_good_night(self) -> None:
        self.link.say(perceived("2", _line("2", at=30)))
        await until(lambda: len(self.model.requests) == 1, "the consult on Bob's line")
        await self.answers()
        assert self.sent == ["talk"] if self.sees_at_once else ["talk", "moor"]

    async def answers(self) -> None:
        await _settle()
        while len(_submits(self.link)) > len(self.sent):
            submit = _submits(self.link)[len(self.sent)]
            kind = submit["request"]["action_type"]
            self.sent.append(kind)
            self._events += 1
            event = str(self._events)
            result = (
                {"rejected": "busy"} if self.refuses(kind) else {"accepted": {"events": [event]}}
            )
            if kind == "talk" and self.sees_at_once:
                self.link.say(self.frame(2, 31, open_now=False, why="busy"))
                await _settle()
            answer = {"t": "result", "token": submit["token"], "result": result}
            self.link.say(json.dumps(answer | {"action_id": str(6 + len(self.sent))}))
            if kind == "talk":
                # The fact comes after the answer: the seat has to wait for it.
                self.link.say(perceived(event, _mine(event, at=30, ends=self.ends)))
            await _settle()

    async def hears(self, event: str, at: int) -> None:
        self._events = int(event)
        self.link.say(perceived(event, _line(event, at=at)))
        await self.answers()

    async def sees(self, seq: int, at: int, **seen: Any) -> None:  # noqa: ANN401
        self.link.say(self.frame(seq, at, **seen))
        await self.answers()

    def told(self) -> str:
        return _prompt(self.model.requests[-1])


def test_hosted_good_night_and_the_boat_is_moored_once(tmp_path: Path) -> None:
    hosted = _Hosted(tmp_path, BOTH, QUIET)

    async def then() -> None:
        await hosted.says_good_night()
        await hosted.sees(2, 39)
        assert hosted.sent == ["talk", "moor"], "the line goes on"
        await hosted.sees(3, 40)
        assert hosted.sent == ["talk", "moor", "moor"]
        await hosted.sees(4, 41)

    run(hosted.plays(then))
    assert hosted.sent == ["talk", "moor", "moor"] and len(hosted.model.requests) == 1
    assert _ends(_decisions(tmp_path)[0]) == {"words": "accepted", "act": "held"}
    assert [each["became"] for each in _log(tmp_path)] == ["accepted"]


@pytest.mark.parametrize(
    ("second", "sent", "told"),
    [
        (_said(BYE | {"words": "Mind the step."}, NOTHING), ["talk"], "I did something else first"),
        (_said(SILENT, BREAD), ["purchase"], "I did something else first"),
        (QUIET, ["moor"], None),
    ],
    ids=["speaks again", "buys bread", "does nothing"],
)
def test_hosted_what_i_do_meanwhile(
    tmp_path: Path, second: str, sent: list[str], told: str | None
) -> None:
    hosted = _Hosted(tmp_path, BOTH, second, QUIET)

    async def then() -> None:
        await hosted.says_good_night()
        await hosted.hears("150", 33)
        await hosted.sees(2, 40)
        await hosted.hears("170", 41)

    run(hosted.plays(then))
    assert hosted.sent == ["talk", "moor", *sent]
    assert ("did not happen" in hosted.told()) == (told is not None)
    if told is not None:
        assert f'What I chose to do ("moor") did not happen: {told}.' in hosted.told()


@pytest.mark.parametrize(
    ("minutes", "after", "becomes"),
    [(10, 600, "accepted"), (10, 601, "lapsed"), (90, 5400, "accepted"), (90, 18_000, "lapsed")],
)
def test_hosted_a_connection_lost_before_it_is_sent(
    tmp_path: Path, minutes: int, after: int, becomes: str
) -> None:
    hosted = _Hosted(tmp_path, BOTH, QUIET)

    async def then() -> None:
        await hosted.says_good_night()
        again = Link(_welcome_at_scale(12), hosted.frame(1, hosted.ends + after))
        hosted.server.plan(again)
        before, hosted.link = hosted.link, again
        before.drop()
        await until(lambda: bool(again.sent), "the seat joins again")
        await _settle()
        again.sent[:0] = _submits(before)
        await hosted.answers()

    run(hosted.plays(then, held_act_minutes=minutes))
    assert hosted.sent == ["talk", "moor", *(["moor"] if becomes == "accepted" else [])]
    assert [each["became"] for each in _log(tmp_path)] == [becomes]


def test_hosted_a_connection_lost_after_it_was_sent(tmp_path: Path) -> None:
    hosted = _Hosted(tmp_path, BOTH, QUIET)

    async def then() -> None:
        await hosted.says_good_night()
        hosted.link.say(hosted.frame(2, 40))
        await until(lambda: len(_submits(hosted.link)) == 3, "the held act is sent")
        again = Link(_welcome_at_scale(12), hosted.frame(1, 45))
        hosted.server.plan(again)
        hosted.link.drop()
        await until(lambda: bool(again.sent), "the seat joins again")
        await _settle()
        assert _submits(again) == [], "it is never sent twice"

    run(hosted.plays(then))
    assert [each["became"] for each in _log(tmp_path)] == ["lost"]


def test_hosted_moved_elsewhere_and_a_restart(tmp_path: Path) -> None:
    first = _Hosted(tmp_path, BOTH, QUIET)
    run(first.plays(first.says_good_night))
    shutil.copytree(tmp_path / "store", tmp_path / "moved" / "store")

    async def nothing() -> None:
        await _settle()

    for root, place, sent in ((tmp_path, None, ["moor"]), (tmp_path / "moved", "71", [])):
        again = _Hosted(root, QUIET)
        again.link = Link(_welcome_at_scale(12), again.frame(1, 45, place=place))
        again.server = ScriptedServer(again.link)
        run(again.plays(nothing))
        assert [s["request"]["action_type"] for s in _submits(again.link)] == sent
        third = _Hosted(root, QUIET)
        third.link = Link(_welcome_at_scale(12), third.frame(1, 50))
        third.server = ScriptedServer(third.link)
        run(third.plays(nothing))
        assert _submits(third.link) == [], "it was taken out before it was sent"


def test_hosted_offers_that_already_say_busy_cost_no_request_and_the_log_replays(
    tmp_path: Path,
) -> None:
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    hosted.sees_at_once = True
    cassette = tmp_path / "cassette.jsonl"
    asked = hosted.model
    hosted.answering = RecordingBackend(asked, cassette, binding="local", model="fake-model")

    async def then() -> None:
        await hosted.says_good_night()
        await hosted.sees(3, 40)

    run(hosted.plays(then))
    run(hosted.answering.aclose())
    assert hosted.sent == ["talk", "moor"] and len(asked.requests) == 1
    (record,) = _decisions(tmp_path)
    assert _ends(record) == {"words": "accepted", "act": "held"} and record.answers == ("accepted",)
    report = run(replay_log(tmp_path / "store" / "alice.decisions.jsonl", cassette))
    assert (report.checked, report.mismatches) == (1, ())


def test_hosted_between_two_connections_it_stays_held(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    submit, refused = ResumingSeat.submit, list[str]()

    async def unconnected(self: ResumingSeat, request: ActionRequest) -> Any:  # noqa: ANN401
        if len(hosted.sent) == 2 and not refused:
            refused.append(request.action_type)
            raise NotConnected
        return await submit(self, request)

    monkeypatch.setattr(ResumingSeat, "submit", unconnected)

    async def then() -> None:
        await hosted.says_good_night()
        await hosted.sees(2, 40)
        assert (refused, hosted.sent) == (["moor"], ["talk", "moor"]), "nothing was sent"
        await hosted.sees(3, 41)

    run(hosted.plays(then))
    assert hosted.sent == ["talk", "moor", "moor"]


def test_hosted_stopped_after_it_was_sent_the_log_says_so(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Whether the world did it is not known any more. The decision's `held` is not left without an end, and the stop goes
    on: whoever stopped the seat is not told that the act came to its end."""
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    do, ended = SeatRunner._do_held_act, list[str]()  # pyright: ignore[reportPrivateUsage]

    async def watched(self: SeatRunner, seat: ResumingSeat, observation: Observation) -> None:
        try:
            await do(self, seat, observation)
        except asyncio.CancelledError:
            ended.append("stopped")
            raise
        ended.append("returned")

    async def then() -> None:
        await hosted.says_good_night()
        monkeypatch.setattr(SeatRunner, "_do_held_act", watched)
        hosted.link.say(hosted.frame(2, 40))
        await until(lambda: len(_submits(hosted.link)) == 3, "the held act is sent")

    run(hosted.plays(then))
    assert [(each["became"], each["at"]) for each in _log(tmp_path)] == [("lost", 40)]
    assert ended == ["stopped"]


def test_hosted_what_i_did_while_it_waited_for_its_turn_ends_it(tmp_path: Path) -> None:
    """My bread is not paid yet as the line ends. The boat waits for that answer, and is then not moored."""
    hosted = _Hosted(tmp_path, BOTH, _said(SILENT, BREAD), QUIET)

    async def then() -> None:
        await hosted.says_good_night()
        hosted.link.say(perceived("150", _line("150", at=33)))
        await until(lambda: len(_submits(hosted.link)) == 3, "the bread is asked for")
        hosted.link.say(hosted.frame(2, 40))
        await hosted.answers()

    run(hosted.plays(then))
    assert hosted.sent == ["talk", "moor", "purchase"]
    assert [(each["became"], each["reason"]) for each in _log(tmp_path)] == [
        ("lapsed", SOMETHING_ELSE)
    ]


def test_hosted_what_i_hold_instead_while_it_waited_for_its_turn_is_not_lost(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The boat waits for its turn. Meanwhile I decide to buy bread after my words instead: the boat is over, and the
    bread, which is held now, is bought when the seat looks next."""
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    do, swapped = SeatRunner._do_held_act, list[int]()  # pyright: ignore[reportPrivateUsage]

    async def meanwhile(self: SeatRunner, seat: ResumingSeat, observation: Observation) -> None:
        held = self._held_acts.held  # pyright: ignore[reportPrivateUsage]
        if swapped or held is None:
            return await do(self, seat, observation)
        async with self._submit_lock:  # pyright: ignore[reportPrivateUsage]
            waits = asyncio.create_task(do(self, seat, observation))
            await _settle()
            bread = held.request.model_copy(
                update={
                    "action_type": "purchase",
                    "payload": held.request.payload.model_copy(
                        update={"action_type": "purchase", "payload": {"item": "bread"}}
                    ),
                }
            )
            self._hold_act(held.model_copy(update={"request": bread}))  # pyright: ignore[reportPrivateUsage]
            swapped.append(1)
        await waits

    async def then() -> None:
        await hosted.says_good_night()
        monkeypatch.setattr(SeatRunner, "_do_held_act", meanwhile)
        await hosted.sees(2, 40)
        assert hosted.sent == ["talk", "moor"], "the boat is not moored any more"
        await hosted.sees(3, 41)

    run(hosted.plays(then))
    assert swapped and hosted.sent == ["talk", "moor", "purchase"]
    assert [(each["action_type"], each["became"]) for each in _log(tmp_path)] == [
        ("moor", "lapsed"),
        ("purchase", "accepted"),
    ]


def test_hosted_moved_while_the_home_was_busy_it_is_not_sent(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Another seat's memory pass can keep the home for as long as one model call."""
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    write, busy = SeatRunner._write_held_act, list[int]()  # pyright: ignore[reportPrivateUsage]

    async def slow(self: SeatRunner) -> None:
        if len(hosted.sent) == 2 and not busy:
            busy.append(1)
            hosted.link.say(hosted.frame(3, 41, place="71"))
            await _settle()
        await write(self)

    async def then() -> None:
        await hosted.says_good_night()
        monkeypatch.setattr(SeatRunner, "_write_held_act", slow)
        await hosted.sees(2, 40)

    run(hosted.plays(then))
    assert busy and hosted.sent == ["talk", "moor"]
    assert [(each["became"], each["reason"]) for each in _log(tmp_path)] == [("lapsed", ELSEWHERE)]


@pytest.mark.parametrize("refused", [False, True], ids=["accepted", "refused"])
def test_hosted_a_scheduled_act_takes_its_place(tmp_path: Path, refused: bool) -> None:
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    hosted.ends, hosted.scheduled = 90, (ScheduledAct.model_validate(NOTICE),)
    hosted.refuses = lambda kind: kind == "moor" or (refused and kind == "publish-notice")

    async def then() -> None:
        await hosted.says_good_night()
        await hosted.sees(2, 60, more=(BOARD,))
        await hosted.sees(3, 90)

    run(hosted.plays(then))
    assert hosted.sent == ["talk", "moor", "publish-notice"]
    assert [(each["became"], each["reason"]) for each in _log(tmp_path)] == [
        ("lapsed", SOMETHING_ELSE)
    ]


def test_hosted_once_handed_back_nobody_does_it_twice(tmp_path: Path) -> None:
    hosted = _Hosted(tmp_path, BOTH, "I would rather not say.")
    hosted.link = Link(welcome(took_over="hosted", time_scale=12), hosted.frame(1, 30))
    hosted.server = ScriptedServer(hosted.link)

    async def then() -> None:
        await hosted.says_good_night()
        first = hosted.link
        hosted.link = Link(welcome(took_over="hosted", time_scale=12), hosted.frame(1, 40))
        hosted.server.plan(hosted.link)
        first.say(perceived("150", _line("150", at=33)))
        await until(lambda: "leave" in first.kinds(), "the handback")
        await until(lambda: bool(hosted.link.sent), "the seat joins again")
        await _settle()
        assert _submits(hosted.link) == []

    run(hosted.plays(then))
    assert [(each["became"], each["reason"]) for each in _log(tmp_path)] == [("lapsed", TOO_LATE)]


def test_hosted_stopped_between_taking_it_out_and_sending_it(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Killed at that instant, the seat has the act nowhere: one is missed, and none is done twice."""
    hosted = _Hosted(tmp_path, BOTH, QUIET)
    killed = tmp_path / "killed"
    write = HeldActs.write

    def then_killed(self: HeldActs, store: Any) -> None:  # noqa: ANN401
        write(self, store)
        if self.held is None and len(hosted.sent) == 2 and not killed.exists():
            shutil.copytree(tmp_path / "store", killed / "store")

    async def then() -> None:
        await hosted.says_good_night()
        monkeypatch.setattr(HeldActs, "write", then_killed)
        await hosted.sees(2, 40)

    run(hosted.plays(then))
    monkeypatch.undo()
    assert killed.exists() and hosted.sent == ["talk", "moor", "moor"]
    again = _Hosted(killed, QUIET)
    again.link = Link(_welcome_at_scale(12), again.frame(1, 45))
    again.server = ScriptedServer(again.link)
    run(again.plays(_settle))
    assert _submits(again.link) == []
    assert EventId("2") == _decisions(tmp_path)[0].input.trigger.event

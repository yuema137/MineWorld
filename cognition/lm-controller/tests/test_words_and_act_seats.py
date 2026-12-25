"""Words and an act in the two seats (`parts`, `ARC-402`): the hosted one, which waits, and the lockstep one.

```text
T-1   lockstep   both halves go in one step; the log replays; only the words' facts rest on what they cite
T-5   hosted     Bob speaks and then ends the talk: the purchase happened at once, the words are dropped
T-7   both       a line whose speaker walked off before it ended is counted, with the switch on or off
T-8   lockstep   the host and the seat name one limit; a retry setting that could pass it is refused at start
T-10  off        nothing of the two-part form reaches the request or the log
T-13  hosted     Bob is still speaking: the words when his line ends, then the walk; newer words drop only the words
```
"""

from __future__ import annotations

import asyncio
import json
import re
import shutil
from collections.abc import Callable
from pathlib import Path
from typing import Any

import pytest
import test_lockstep_seat
from mineworld_sdk.wire.ids import EntityId, EventId, WorldInstanceId
from scripted_seat import INSTANCE as HOSTED_INSTANCE
from scripted_seat import OBSERVER, FakeClock, Link, ScriptedServer, perceived, spoke, until
from support import completion, run
from test_lockstep_seat import INSTANCE, FakeRun, hello, serve
from test_speaking_hold import (
    BOB,
    LINE_ENDS,
    _Answers,  # pyright: ignore[reportPrivateUsage]
    _counters,  # pyright: ignore[reportPrivateUsage]
    _ended,  # pyright: ignore[reportPrivateUsage]
    _line,  # pyright: ignore[reportPrivateUsage]
    _observation,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _submits,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
    watch_wakes_last,
)

from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.controller.lockstep import MAX_SUBMITS
from mineworld_cognition.controller.log import (
    DecisionRecord,
    counters_from,
    read_decisions,
    replay_log,
)
from mineworld_cognition.controller.parts_prompt import TOGETHER
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.provenance import SaidFrom
from mineworld_cognition.controller.reach import Reach
from mineworld_cognition.record import RecordingBackend

ROOT = Path(__file__).resolve().parents[3]
ON: dict[str, object] = {"words_with_act": True}
PARK = "40"
BUY: dict[str, Any] = {"act": "attempt", "offer": 1}
WALK: dict[str, Any] = {"act": "attempt", "offer": 2}


def _both(act: dict[str, Any]) -> str:
    words = {"talk": "say", "to": "Bob", "words": "Good morning, Bob."}
    return json.dumps(words | act | {"recalls": []})


def _seen(at: int, *, speaking_until: int | None = None, bob: bool = True) -> dict[str, Any]:
    """Bob beside me, bread for sale and a park to walk to; without `bob`, he has gone."""
    seen = _observation(at, speaking_until=speaking_until)
    talk = seen["affordances"][0]
    bread = {**talk, "action_type": "purchase", "target": None, "payload": {"item": "bread"}}
    walk = {
        **bread,
        "action_type": "walk-to",
        "payload": {"to": {"place": {"place": {"entity": PARK, "entity_type": "place"}}}},
    }
    if not bob:
        seen["entities"] = []
    offered = [{**offer, "available": True, "unavailable_reason": None} for offer in (bread, walk)]
    return seen | {"affordances": [*([talk] if bob else []), *offered]}


def _decisions(tmp_path: Path) -> list[DecisionRecord]:
    path = tmp_path / "store" / "alice.decisions.jsonl"
    return read_decisions(path) if path.exists() else []


def _ends(record: DecisionRecord) -> dict[str, str]:
    return {part.part: part.end for part in record.record.parts}


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


class _Hosted:
    """The real `SeatRunner` against a scripted server. `sent` is every request, in order, each accepted at once."""

    def __init__(self, tmp_path: Path, backend: _Answers) -> None:
        self.tmp_path = tmp_path
        self.backend = backend
        self.link = Link(_welcome_at_scale(12), self.frame(1, 4, speaking_until=LINE_ENDS))
        self.sent: list[str] = []

    def frame(self, seq: int, at: int, *, speaking_until: int | None) -> str:
        acted = str(6 + len(self.sent)) if seq > 1 and self.sent else None
        return json.dumps(
            {
                "t": "observation",
                "seq": seq,
                "revision": 1,
                "acted_through": acted,
                "observation": _seen(at, speaking_until=speaking_until),
            }
        )

    async def serves(self, then: Callable[[], Any]) -> None:
        runner = _runner(
            self.tmp_path, ScriptedServer(self.link), self.backend, FakeClock(), words_with_act=True
        )
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in self.link.kinds(), "the join")
        self.link.say(perceived("2", _line("2", at=4, ends=LINE_ENDS)))
        await until(lambda: len(self.backend.requests) == 1, "the consult on Bob's line")
        await self.answered()
        await then()
        await _stop(task)

    async def answered(self) -> None:
        """Accepts every request the seat sends until it sends no more."""
        await _settle()
        while len(_submits(self.link)) > len(self.sent):
            submit = _submits(self.link)[len(self.sent)]
            self.sent.append(submit["request"]["action_type"])
            result = {"accepted": {"events": [str(50 + len(self.sent))]}}
            answer = {"t": "result", "token": submit["token"], "result": result}
            self.link.say(json.dumps(answer | {"action_id": str(6 + len(self.sent))}))
            await _settle()


def test_hosted_the_purchase_does_not_wait_and_stands_when_the_talk_ends(tmp_path: Path) -> None:
    hosted = _Hosted(tmp_path, _Answers(_both(BUY)))

    async def then() -> None:
        assert hosted.sent == ["purchase"], "bought while Bob is still speaking"
        hosted.link.say(perceived("3", _ended("3", 10)))
        await _settle()
        hosted.link.say(hosted.frame(2, LINE_ENDS, speaking_until=None))
        await hosted.answered()

    run(hosted.serves(then))
    (record,) = _decisions(tmp_path)
    assert hosted.sent == ["purchase"]
    assert (record.record.outcome, _ends(record)) == (
        "acted",
        {"act": "accepted", "words": "dropped"},
    )
    counters = _counters(tmp_path)
    assert (counters["dropped_words"], counters["dropped_held"], counters["dropped"]) == (1, 1, 0)


def test_hosted_the_walk_waits_for_the_words_and_the_words_for_the_line(tmp_path: Path) -> None:
    hosted = _Hosted(tmp_path, _Answers(_both(WALK)))

    async def then() -> None:
        assert hosted.sent == []
        hosted.link.say(hosted.frame(2, LINE_ENDS, speaking_until=None))
        await hosted.answered()

    run(hosted.serves(then))
    assert hosted.sent == ["talk", "walk-to"]


@pytest.mark.parametrize(
    ("act", "sent"), [(BUY, ["purchase", "talk"]), (WALK, ["talk", "walk-to"])]
)
def test_hosted_held_words_are_built_from_the_observation_that_released_them(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, act: dict[str, Any], sent: list[str]
) -> None:
    delayed = watch_wakes_last(monkeypatch)
    hosted = _Hosted(tmp_path, _Answers(_both(act)))

    async def then() -> None:
        hosted.link.say(hosted.frame(2, LINE_ENDS, speaking_until=None))
        await hosted.answered()

    run(hosted.serves(then))
    assert delayed == [1, 2]
    assert hosted.sent == sent


@pytest.mark.parametrize(("act", "sent"), [(BUY, "purchase"), (WALK, "walk-to")])
def test_hosted_newer_words_drop_the_answer_but_not_the_act(
    tmp_path: Path, act: dict[str, Any], sent: str
) -> None:
    hosted = _Hosted(tmp_path, _Answers(_both(act)))

    async def then() -> None:
        hosted.link.say(perceived("3", _line("3", at=12, ends=30)))
        await _settle()
        hosted.link.say(hosted.frame(2, 13, speaking_until=30))
        await hosted.answered()

    run(hosted.serves(then))
    first = _decisions(tmp_path)[0]
    assert hosted.sent[0] == sent and first.answers == ("accepted",)
    assert (first.record.outcome, _ends(first)["words"]) == ("acted", "dropped")
    counters = _counters(tmp_path)
    assert counters["preempted_consults"] == 0
    # The newer line is asked about next, unless I set out: a line from before that is no longer answered (#825).
    moved_on = act is WALK
    assert (counters["unasked_moved_on"], len(hosted.backend.requests)) == (moved_on, 2 - moved_on)


def test_hosted_the_next_prompt_says_which_words_were_not_said(tmp_path: Path) -> None:
    hosted = _Hosted(tmp_path, _Answers(_both(BUY)))

    async def then() -> None:
        hosted.link.say(perceived("3", _line("3", at=12, ends=30)))
        await _settle()
        hosted.link.say(hosted.frame(2, 13, speaking_until=30))
        await hosted.answered()

    run(hosted.serves(then))
    unsaid = "Day 1 00:00: What I wanted to say to Bob was not said: they had said something else by then."
    assert [unsaid in _prompt(request) for request in hosted.backend.requests] == [False, True]


# ── Lockstep ──────────────────────────────────────────────────────────────────────────────────────


def _step(at: int, *facts: dict[str, Any], **seen: Any) -> dict[str, Any]:  # noqa: ANN401
    return {
        "t": "step",
        "seat": "alice",
        "at": at,
        "observation": _seen(at, **seen),
        "perceived": list(facts),
        "through": facts[-1]["id"] if facts else None,
    }


def test_lockstep_sends_both_in_one_step_and_the_log_replays(tmp_path: Path) -> None:
    cassette = tmp_path / "cassette.jsonl"
    backend = RecordingBackend(_Answers(_both(BUY)), cassette, binding="local", model="fake-model")
    frames = [hello(), _step(30, _line("2", at=30, ends=None)), {"t": "bye"}]
    status, fake = serve(tmp_path, frames, backend, accept=True, controller=ON)
    assert (status, fake.kinds()) == (0, ["ready", "submit", "submit", "done"])
    sent = [frame["request"]["action_type"] for frame in fake.received if frame["t"] == "submit"]
    assert sent == ["talk", "purchase"]
    (record,) = _decisions(tmp_path)
    assert record.input.words_with_act and record.answers == ("accepted", "accepted")
    report = run(replay_log(tmp_path / "store" / "alice.decisions.jsonl", cassette))
    assert (report.checked, report.mismatches) == (1, ())


@pytest.mark.parametrize("words", ["Good morning, Bob.", "Ask Marco for it."])
def test_an_answer_with_both_halves_refused_replays(tmp_path: Path, words: str) -> None:
    """The world refuses both requests of one answer, whose attempt keeps one failure. The replay shows both again. With
    a name nobody bears, the log says that the words were never said, and why."""
    cassette = tmp_path / "cassette.jsonl"
    said = json.dumps(json.loads(_both(BUY)) | {"words": words})
    backend = RecordingBackend(_Answers(said), cassette, binding="local", model="fake-model")
    frames = [hello(), _step(30, _line("2", at=30, ends=None)), {"t": "bye"}]
    serve(tmp_path, frames, backend, controller=ON)
    (record,) = _decisions(tmp_path)
    named = "Marco" in words
    assert len(record.record.refusals) == (2 if named else 4)
    assert record.record.cause == ("unknown_name" if named else "semantic")
    assert _counters(tmp_path)["unsaid_names"] == named
    report = run(replay_log(tmp_path / "store" / "alice.decisions.jsonl", cassette))
    assert (report.checked, report.mismatches) == (1, ())


class _Turns(_Answers):
    """Each answer in turn, the last one again for every later question."""

    def __init__(self, *texts: str) -> None:
        super().__init__(texts[-1])
        self._texts = [*texts[:-1]]

    async def complete(self, request: CompletionRequest) -> Completion:
        last = await super().complete(request)
        return completion(self._texts.pop(0)) if self._texts else last


class _Shop(FakeRun):
    """The run's side of a shop that sells nothing: what I say is said, and I perceive it as fact 9; every other
    request is refused as busy."""

    def write(self, line: str) -> None:
        frame = json.loads(line)
        said = frame["t"] == "submit" and frame["request"]["action_type"] == "talk"
        self._result = {"accepted": {"events": ["9"]}} if said else {"rejected": "busy"}
        super().write(line)
        if said:
            mine = spoke("9", speaker=OBSERVER, utterance="Good morning, Bob.", at=30)
            answer = json.loads(self._to_send.popleft())
            self._to_send.appendleft(json.dumps(answer | {"perceived": [mine], "through": "9"}))


UNMET = 'Day 1 00:00: What I chose to do ("purchase") did not happen: busy.'


@pytest.fixture
def shop(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(test_lockstep_seat, "FakeRun", _Shop)


def _prompt(request: CompletionRequest) -> str:
    return request.messages[1].text


@pytest.mark.usefixtures("shop")
@pytest.mark.parametrize("stopped", [False, True])
def test_lockstep_the_next_prompt_says_once_what_did_not_happen(
    tmp_path: Path, stopped: bool
) -> None:
    """The person who said something remembers it; that the purchase came to nothing they are told, once, also when
    the run was stopped and resumed in between."""
    later = [_step(at, _line(event, at=at, ends=None)) for at, event in ((60, "12"), (90, "14"))]
    first, bye = [hello(), _step(30, _line("2", at=30, ends=None))], {"t": "bye"}
    before = _Turns(_both(BUY), json.dumps(BUY), _both({"act": "nothing", "offer": None}))
    if stopped:
        serve(tmp_path, [*first, bye], before, controller=ON)
        after = _Answers(_both({"act": "nothing", "offer": None}))
        since = hello() | {"since": {"alice": "9"}}
        status, _fake = serve(tmp_path, [since, *later, bye], after, controller=ON)
        asked = after.requests
    else:
        status, _fake = serve(tmp_path, [*first, *later, bye], before, controller=ON)
        asked = before.requests[2:]
    assert status == 0
    assert [UNMET in _prompt(request) for request in asked] == [True, False]
    assert [record.input.unmet for record in _decisions(tmp_path)] == [(), (UNMET,), ()]


@pytest.mark.usefixtures("shop")
def test_lockstep_what_did_not_happen_keeps_its_own_time_overnight(tmp_path: Path) -> None:
    evening, morning = 21 * 3600 + 40 * 60, 86_400 + 5 * 3600 + 40 * 60
    frames = [
        hello(),
        *(_step(at, _line(e, at=at, ends=None)) for at, e in ((evening, "2"), (morning, "12"))),
    ]
    backend = _Turns(_both(BUY), json.dumps(BUY), _both({"act": "nothing", "offer": None}))
    serve(tmp_path, [*frames, {"t": "bye"}], backend, controller=ON)
    last = _prompt(backend.requests[-1])
    assert UNMET.replace("Day 1 00:00", "Day 1 21:40") in last


@pytest.mark.usefixtures("shop")
def test_lockstep_switched_off_a_refused_act_is_told_nowhere(tmp_path: Path) -> None:
    act: dict[str, object] = {"act": "attempt", "to": None, "words": "", "offer": 1, "recalls": []}
    frames = [hello(), *(_step(at, _line(e, at=at, ends=None)) for at, e in ((30, "2"), (60, "4")))]
    backend = _Answers(json.dumps(act))
    serve(tmp_path, [*frames, {"t": "bye"}], backend)
    assert len(backend.requests) == 4
    assert "did not happen" not in "".join(map(_prompt, backend.requests))
    assert "unmet" not in (tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8")


@pytest.mark.usefixtures("shop")
def test_lockstep_killed_while_the_refused_act_is_asked_again_it_resumes(tmp_path: Path) -> None:
    """The words are in the world and the model is asked about the act again when the process dies. The save resumes
    after that instant; nothing is sent twice."""
    killed = tmp_path / "killed"

    class _Dies(_Answers):
        async def complete(self, request: CompletionRequest) -> Completion:
            if len(self.requests) == 1:
                shutil.copytree(tmp_path / "store", killed / "store")
            return await super().complete(request)

    step = _step(30, _line("2", at=30, ends=None))
    serve(tmp_path, [hello(), step, {"t": "bye"}], _Dies(_both(BUY)), controller=ON)
    assert killed.is_dir(), "the second question was asked"

    again = _Answers(_both({"act": "nothing", "offer": None}))
    since = hello() | {"since": {"alice": "9"}}
    frames = [since, step, _step(60, _line("12", at=60, ends=None)), {"t": "bye"}]
    status, fake = serve(killed, frames, again, controller=ON)
    assert (status, fake.kinds()) == (0, ["ready", "done", "submit", "done"])
    assert len(again.requests) == 1, "the instant of the kill is not decided again"


@pytest.mark.usefixtures("shop")
def test_a_gain_told_before_a_kill_inside_the_decision_is_saved_as_told(tmp_path: Path) -> None:
    """The model has read of the gain and answered; the save made between its two requests says so (`received`)."""

    def holding(frame: dict[str, Any], count: int) -> dict[str, Any]:
        entry = {"item": {"entity": "19", "entity_type": "item"}, "count": count}
        held = {"held": [entry] if count else []}
        record = {"entity": OBSERVER, "component_type": "holdings", "schema_version": 1}
        bob = frame["observation"]["entities"][0]
        me = bob | {"id": OBSERVER, "components": [record | {"payload": held}]}
        frame["observation"]["entities"].append(me)
        return frame

    saved: list[dict[str, Any]] = []

    class _Looks(_Answers):
        async def complete(self, request: CompletionRequest) -> Completion:
            if len(self.requests) == 1:
                path = tmp_path / "store" / "alice.lockstep.json"
                saved.append(json.loads(path.read_text(encoding="utf-8"))["received"])
            return await super().complete(request)

    frames = [hello(), holding(_step(30), 0), holding(_step(60), 1), {"t": "bye"}]
    model = _Looks(_both(BUY))
    serve(tmp_path, frames, model, controller=ON | {"notice_received": True})
    assert "I now have: an item." in model.requests[0].messages[1].text
    assert [(each["waiting"], each["telling"]) for each in saved] == [([], [])]


def test_only_the_words_facts_rest_on_what_they_cite(tmp_path: Path) -> None:
    frames = [hello(), _step(30, _line("2", at=30, ends=None)), {"t": "bye"}]
    serve(tmp_path, frames, _Answers(_both(BUY)), accept=True, controller=ON)
    (record,) = _decisions(tmp_path)
    words, act = record.record.parts
    proposal = record.record.proposal
    assert proposal is not None
    parts = (
        words.model_copy(update={"events": (EventId("8"),)}),
        act.model_copy(update={"events": (EventId("9"),)}),
    )
    cited = record.record.model_copy(
        update={"parts": parts, "proposal": proposal.model_copy(update={"recalls": ("L0",)})}
    )
    index = SaidFrom(WorldInstanceId(INSTANCE))
    index.add(record.model_copy(update={"record": cited, "said": (EventId("8"), EventId("9"))}))
    assert list(index._cites) == ["8"]  # pyright: ignore[reportPrivateUsage]
    assert HOSTED_INSTANCE == INSTANCE


def test_the_host_and_the_seat_name_the_same_limit() -> None:
    frames = (ROOT / "tools/cli/src/lockstep/frames.rs").read_text(encoding="utf-8")
    declared = re.search(r"pub const MAX_SUBMITS: u8 = (\d+);", frames)
    assert declared is not None and int(declared[1]) == MAX_SUBMITS


def test_more_tries_than_a_step_can_carry_are_refused_at_start(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    three: dict[str, object] = {"semantic": {"policy": "fixed", "parameters": {"attempts": 3}}}
    frames = [hello(), {"t": "bye"}]
    status, fake = serve(tmp_path, frames, _Answers(""), retry=three)
    assert (status, fake.kinds()) == (0, ["ready"]), "one act an answer: no more than before"
    status, _fake = serve(tmp_path, frames, _Answers(""), retry=three, controller=ON)
    said = capsys.readouterr().err
    assert status == 1 and "7 requests in one step" in said and "at most 5" in said


# ── Lines nobody could answer any more ────────────────────────────────────────────────────────────


@pytest.mark.parametrize("controller", [ON, {}], ids=["on", "off"])
@pytest.mark.parametrize("stays", [True, False])
def test_a_consult_on_a_line_whose_speaker_walked_off_is_counted(
    tmp_path: Path, controller: dict[str, object], stays: bool
) -> None:
    nothing: dict[str, Any] = {
        "act": "nothing",
        "to": None,
        "words": "",
        "offer": None,
        "recalls": [],
    }
    frames = [
        hello(),
        _step(30, _line("2", at=30, ends=45), speaking_until=45),
        _step(60, bob=stays),
        {"t": "bye"},
    ]
    backend = _Answers(json.dumps(nothing | ({"talk": "none"} if controller else {})))
    status, _fake = serve(tmp_path, frames, backend, controller=controller)
    assert (status, len(backend.requests)) == (0, 1)
    assert _counters(tmp_path)["reply_out_of_reach"] == (0 if stays else 1)


def test_a_line_is_judged_at_its_end_whether_the_consult_began_before_or_after() -> None:
    from mineworld_sdk.wire.contract import Observation

    def observed(at: int, *, bob: bool) -> Observation:
        return Observation.model_validate(_seen(at, bob=bob))

    line = Trigger(event=EventId("2"), kind="spoken_to", speaker=EntityId(BOB), words="", until=45)
    early, late, resumed = Reach(), Reach(), Reach()
    for reach in (early, late):
        reach.heard(line)
    early.consulted(line)
    for reach in (early, late):
        reach.observed(observed(44, bob=False))
        assert reach.count == 0
        reach.observed(observed(45, bob=False))
        reach.observed(observed(60, bob=True))
    assert late.left([line]) == ("2",)
    resumed.restore(late.left([line]), [line], at=60)
    resumed.observed(observed(61, bob=True))
    for reach in (late, resumed):
        reach.consulted(line)
    assert (early.count, late.count, resumed.count) == (1, 1, 1)


# ── Switched off ──────────────────────────────────────────────────────────────────────────────────


def test_switched_off_nothing_of_the_two_part_form_is_asked_or_logged(tmp_path: Path) -> None:
    choice: dict[str, Any] = {
        "act": "say",
        "to": "Bob",
        "words": "One bread, please.",
        "offer": 1,
        "recalls": [],
    }
    backend = _Answers(json.dumps(choice))
    frames = [hello(), _step(30, _line("2", at=30, ends=None)), {"t": "bye"}]
    serve(tmp_path, frames, backend, accept=True)
    (request,) = backend.requests
    assert TOGETHER not in "".join(message.text for message in request.messages)
    schema = request.output_schema
    assert isinstance(schema, dict) and isinstance(schema["required"], list)
    assert "talk" not in schema["required"] and request.sampling.max_output_tokens == 256
    (record,) = _decisions(tmp_path)
    logged = record.model_dump(mode="json")
    assert "parts" not in logged["record"]
    assert not {"words_with_act", "answer_tokens"} & set(logged["input"])
    assert counters_from([record]).unused_field == 1, "the dropped offer is only counted"

"""What somebody tells me is a change I notice (`told`, `pr-mt2b-told-occasions.md` §6).

```text
kinds        every worded kind is told or left out, and which is said here
line         the owner's words, once, in one thought, and never in place of a person's
not told     others' affairs, my own act, an item changing hands, what was there before I looked, the switch off
stand-in     what it does for me raises no thought
untold       a consult that was not answered, or a night, has told nothing: the line comes later, with its time
kept         a run or a hosted seat that starts again goes on with what waits
missed       what happened while my controller was away is told once when it is back (#1091)
```
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

import pytest
from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EventId
from scripted_seat import OBSERVER, FakeClock, Link, ScriptedServer, perceived, spoke, until
from support import completion, run
from test_lockstep_seat import hello, serve, step
from test_notice_received import (
    BOB,
    BREAD,
    _bought,  # pyright: ignore[reportPrivateUsage]
    _handed,  # pyright: ignore[reportPrivateUsage]
    _Model,  # pyright: ignore[reportPrivateUsage]
    _seen,  # pyright: ignore[reportPrivateUsage]
)
from test_speaking_hold import (
    SAY_TO_BOB,
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _talk_to_bob,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.telling import Notice
from mineworld_cognition.controller.told import LEFT_OUT, Told
from mineworld_cognition.memory.names import NameBook

WORDINGS = Path(__file__).resolve().parents[3] / "systems/installed/tests/wordings.fingerprint"
ON: dict[str, object] = {"notice_told": True, "think_every_minutes": 0}
ORG = "30"
BALLOT, NOTICE, WAGE = "Ballot 1 is open.", "Mart posted: «Closed.»", "I am owed my wage."

TOLD_KINDS = {
    "a matter of the town": {
        "ballot-opened",
        "ballot-passed-over",
        "ballot-closed",
        "provision-enacted",
        "provision-repealed",
    },
    "a notice sent to me": {"notice-published", "notice-withdrawn"},
    "my pay": {
        "wage-due",
        "wage-unpaid",
        "wage-deduction-due",
        "deduction-unpaid",
        "money-transferred",
    },
    "my work": {"hired", "shift-ended"},
    "being late, unless `complaint` tells it": {"late-for-shift"},
}


def _kinds(fingerprint: str) -> set[str]:
    """The kinds of fact in the wording fingerprint. `wordings.rs` writes a fact as `pack kind perspective`, a tab and
    its text. A phrase that a pack lends to other texts (what a ballot or a notice says a rule costs) has a longer
    name and no perspective: nobody perceives it as a fact."""
    kinds: set[str] = set()
    for line in fingerprint.splitlines():
        if not line or line.startswith("#"):
            continue
        name = line.split("\t")[0].split()
        if len(name) == 3:
            assert name[2] in {"actor", "other"}, f"a perspective this test does not know: {line}"
            kinds.add(name[1])
        else:
            assert len(name) > 3 and name[-1] not in {"actor", "other"}, (
                f"neither a fact nor a phrase: {line}"
            )
    return kinds


def test_a_phrase_in_the_fingerprint_is_no_kind_of_fact() -> None:
    fact = "employment hired actor\tI was hired.\nemployment hired other\t{0} was hired.\n"
    phrase = "employment terms ballot fine 1 stands\tNow, a late shift costs {0}.\n"
    assert _kinds("# a comment\n" + fact + phrase) == {"hired"}
    for unknown in (
        "employment hired witness\tx",
        "employment hired\tx",
        "employment hired late actor\tx",
    ):
        with pytest.raises(AssertionError):
            _kinds(unknown)


def test_every_worded_kind_is_told_or_left_out_on_purpose() -> None:
    """A PR that words another kind meets this test. It adds the kind to `LEFT_OUT`, not to `TOLD_KINDS`: a wording alone
    must not make people think more often. It is told once the thoughts it raises in a stored run have been counted."""
    worded = _kinds(WORDINGS.read_text(encoding="utf-8"))
    told = {kind for kinds in TOLD_KINDS.values() for kind in kinds}
    assert told.isdisjoint(LEFT_OUT)
    assert worded == told | set(LEFT_OUT)


def _fact(
    event: int,
    kind: str,
    line: str,
    at: int,
    *,
    about: tuple[str, ...] = (),
    to: object = "public",
    request: str | None = None,
) -> dict[str, Any]:
    """A fact as its owner words it for me."""
    body: dict[str, Any] = {"event_type": kind, "schema_version": 1, "payload": {}}
    return spoke(str(event), speaker=BOB, at=at) | {
        "event_type": kind,
        "payload": body,
        "subjects": list(about),
        "participants": list(about),
        "visibility": to,
        "place": None,
        "provenance": {"emitted_by": "test", "controller_decision": request},
        "wording": {"text": line, "refs": [], "rule": None},
    }


def _opened(event: int, at: int) -> dict[str, Any]:
    return _fact(event, "ballot-opened", BALLOT, at)


def _posted(event: int, at: int, request: str | None = None) -> dict[str, Any]:
    to = {"entities": [OBSERVER, ORG]}
    return _fact(event, "notice-published", NOTICE, at, about=(ORG,), to=to, request=request)


def _look(at: int, *facts: dict[str, Any], asleep: bool = False) -> dict[str, Any]:
    return _seen(step(at, *facts), {}, asleep=asleep)


def _lockstep(
    tmp_path: Path,
    *steps: dict[str, Any],
    model: _Model | None = None,
    since: str | None = None,
    **controller: object,
) -> list[str]:
    model = _Model() if model is None else model
    tmp_path.mkdir(exist_ok=True)
    first = hello() | {"since": {"alice": since}}
    status, _ = serve(tmp_path, [first, *steps, {"t": "bye"}], model, controller=ON | controller)
    assert status == 0
    return model.told


def _saved(tmp_path: Path) -> dict[str, Any]:
    text = (tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8")
    return json.loads(text)


@pytest.mark.parametrize(
    ("facts", "lines"),
    [
        ([_opened(2, 60)], [BALLOT]),
        ([_posted(2, 60)], [NOTICE]),
        (
            [
                _fact(2, "wage-due", WAGE, 60, about=(OBSERVER,), to="participants"),
                _opened(3, 60),
            ],
            [f"{WAGE}\n{BALLOT}"],
        ),
        # Somebody else's request may well be what tells me something: a notice they post, a vote that is the last.
        ([_posted(2, 60, request="8")], [NOTICE]),
        ([_fact(2, "wage-due", WAGE, 60, about=("77",))], []),
        ([_fact(2, "voted", "I voted.", 60, about=(OBSERVER,), to="participants")], []),
        ([_opened(2, 60) | {"wording": None}], []),
    ],
    ids=[
        "about nobody",
        "sent to me",
        "two at once",
        "by a request of another",
        "about another",
        "left out",
        "not worded",
    ],
)
def test_what_is_told_to_me_is_one_thought_in_its_owners_words(
    tmp_path: Path, facts: list[dict[str, Any]], lines: list[str]
) -> None:
    assert _lockstep(tmp_path, _look(30), _look(60, *facts), _look(90), _look(120)) == lines
    records = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert [each.input.trigger.kind for each in records] == ["told"] * len(lines)


def test_the_switch_off_and_the_first_observation_tell_nothing(tmp_path: Path) -> None:
    steps = (_look(30, _opened(2, 30)), _look(60), _look(90, _opened(3, 90)))
    assert _lockstep(tmp_path / "on", *steps) == [BALLOT]
    assert _lockstep(tmp_path / "off", *steps, notice_told=False) == []
    assert "told" not in _saved(tmp_path / "off")
    log = (tmp_path / "off" / "store" / "alice.decisions.jsonl").read_text(encoding="utf-8")
    assert '"told"' not in log


@pytest.mark.parametrize("received", [False, True])
def test_an_item_that_changes_hands_is_never_told_here(tmp_path: Path, received: bool) -> None:
    """Neither the item nor the money of the same request; with `notice_received` it is told there, once."""
    owned = {"provenance": {"emitted_by": "test", "controller_decision": "8"}}
    worded: dict[str, Any] = {"wording": {"text": "WRONG", "refs": [], "rule": None}}
    paid = _fact(4, "money-transferred", "WRONG", 60, about=(OBSERVER,), request="8")
    facts = [each | owned | worded for each in _bought(2, BREAD, 60)]
    gift = _handed("5", BREAD, BOB, 60) | worded
    steps = (
        _look(30),
        _seen(step(60, *facts, paid, gift), {BREAD: 2}),
        _seen(step(90), {BREAD: 2}),
    )
    told = _lockstep(tmp_path, *steps, notice_received=received)
    assert told == (["I now have: Bread (2) from Mart and Bob."] if received else [])


def test_a_line_said_to_me_goes_first_and_what_i_was_told_after_it(tmp_path: Path) -> None:
    told = _lockstep(
        tmp_path,
        _look(30),
        _look(60, _opened(2, 60), spoke("3", speaker=BOB, at=60)),
        _look(90),
        _look(120),
    )
    assert "Bob said to me" in told[0]
    assert BALLOT not in told[0]
    assert told[1:] == [BALLOT]


def test_what_came_while_asleep_is_told_on_waking_with_its_time(tmp_path: Path) -> None:
    told = _lockstep(
        tmp_path,
        _look(30),
        _look(3600, _opened(2, 3600), asleep=True),
        _look(7200, asleep=True),
        _look(7230),
        _look(7260),
    )
    assert told == [f"I notice that I am awake again.\nDay 1 01:00: {BALLOT}"]


class _Garbled(_Model):
    """Its answers cannot be used, so the stand-in acts after each."""

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        await super().complete(request)
        return completion("{")


def test_what_my_stand_in_does_raises_no_thought(tmp_path: Path) -> None:
    """The answer at 60 s was of no use, and the stand-in posted a notice there. A thought about that would fail too and
    call the stand-in again. It is told beside the next news."""
    posted = _posted(3, 60, request="9")
    steps = [_look(30), _look(60, _opened(2, 60)), _look(90, posted), _look(120)]
    told = _lockstep(tmp_path / "a", *steps, model=_Garbled(), max_calls=1)
    assert told == [BALLOT]
    steps.append(_look(150, _opened(4, 150)))
    told = _lockstep(tmp_path / "b", *steps, model=_Garbled(), max_calls=1)
    assert told == [BALLOT, f"Day 1 00:01: {NOTICE}\n{BALLOT}"]


def test_each_failure_in_a_row_covers_what_the_stand_in_did_then(tmp_path: Path) -> None:
    steps = [
        _look(30),
        _look(60, _opened(2, 60)),
        _look(90, _posted(3, 60, request="9")),
        _look(120, _opened(4, 120)),
        _look(150, _posted(5, 120, request="10")),
        _look(180),
    ]
    told = _lockstep(tmp_path, *steps, model=_Garbled(), max_calls=1)
    assert told == [BALLOT, f"Day 1 00:01: {NOTICE}\n{BALLOT}"]


def test_a_fact_of_the_failed_second_that_nobody_asked_for_raises_a_thought(tmp_path: Path) -> None:
    steps = [_look(30), _look(60, _opened(2, 60)), _look(90, _posted(3, 60)), _look(120)]
    assert _lockstep(tmp_path, *steps, model=_Garbled(), max_calls=1) == [BALLOT, NOTICE]


def test_what_no_model_heard_joins_the_next_thought_with_its_time(tmp_path: Path) -> None:
    """One call a day, and Bob's words take the first day's."""
    model, day = _Model(), 86_400
    steps = [
        _look(30, spoke("2", speaker=BOB, at=30)),
        _look(60, _opened(3, 60)),
        *(_look(at) for at in (90, 120, day + 30)),
        _look(day + 60, _posted(4, day + 60)),
        _look(day + 90),
    ]
    frames = [hello(), *steps, {"t": "bye"}]
    status, _ = serve(tmp_path, frames, model, controller=ON, budgets={"calls_per_world_day": 1})
    assert status == 0
    assert model.told[1:] == [f"Day 1 00:01: {BALLOT}\n{NOTICE}"]
    records = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert [each.record.outcome for each in records] == ["chose", "budget", "chose"]


async def _restarted(
    tmp_path: Path, model: _Model, at: int, *backfill: str, dated_after: int = 10
) -> list[dict[str, Any]]:
    """A hosted seat's second life: the server sends what it missed first, and only then what it sees."""
    link = Link(_welcome_at_scale(12), *backfill)
    runner = _runner(
        tmp_path,
        ScriptedServer(link),
        model,
        FakeClock(),
        notice_told=True,
        told_dated_after_minutes=dated_after,
    )
    task = asyncio.create_task(runner.run())
    await until(lambda: "join" in link.kinds(), "the join")
    await _settle()
    for seq in (1, 2):
        link.say(_frame(seq, at))
        await _settle()
    await _stop(task)
    return link.joins()


def test_what_happened_while_my_controller_was_away_is_told_once_when_it_is_back(
    tmp_path: Path,
) -> None:
    tell = perceived("2", _opened(2, 60))
    assert run(_hosted(tmp_path, _Model(), _frame(1, 30), tell, _frame(2, 60))) == [BALLOT]
    again = _Model()
    missed = perceived("3", _opened(2, 60), _posted(3, 90))
    (join,) = run(_restarted(tmp_path, again, 120, missed))
    assert again.told == [NOTICE], "the ballot was told before the stop"
    assert join["perceived"] == {"since": None}
    late = _Model()
    run(_restarted(tmp_path, late, 7200, perceived("4", _posted(3, 90), _posted(4, 120))))
    (line,) = late.told
    assert line.endswith(f"Day 1 00:02: {NOTICE}"), "two hours later it says when"
    assert line.count(NOTICE) == 1


def _by(fact: dict[str, Any], who: str) -> dict[str, Any]:
    """`fact`, decided by a person, and its payload names `who` as governance and notices state it."""
    person = {"entity": who, "entity_type": "person"}
    ballot = fact["event_type"] == "ballot-opened"
    body = {"proposer": person} if ballot else {"notice": {"publisher": person}}
    named = fact["payload"] | {"payload": body}
    decided = fact["provenance"] | {"controller_decision": "7"}
    return fact | {"payload": named, "provenance": decided}


def test_what_my_stand_in_did_while_my_controller_was_away_raises_no_thought(
    tmp_path: Path,
) -> None:
    assert run(_hosted(tmp_path, _Model(), _frame(1, 30))) == []
    alone, model = _Model(), _Model()
    proposed = _by(_opened(2, 60), OBSERVER)
    run(_restarted(tmp_path, alone, 90, perceived("2", proposed)))
    assert alone.told == []
    # Also when it comes in a later frame of what I missed. Both join the thought that my pay raises.
    paid = _fact(3, "wage-due", WAGE, 60, about=(OBSERVER, ORG))
    posted = _by(_posted(4, 60), OBSERVER)
    run(_restarted(tmp_path, model, 90, perceived("3", paid), perceived("4", posted)))
    (line,) = model.told
    assert line.endswith(f"Day 1 00:01: {BALLOT}\n{WAGE}\nDay 1 00:01: {NOTICE}")


def test_what_somebody_else_decided_about_me_while_i_was_away_raises_a_thought(
    tmp_path: Path,
) -> None:
    """A manager's fine names me first, though I did not decide it; a ballot is its proposer's."""
    line = "My employer docked me $5."
    fine = _fact(2, "wage-deduction-due", line, 60, about=(OBSERVER, ORG), request="7")
    others = _by(_opened(2, 60), BOB)
    for name, fact, words in (("fine", fine, line), ("ballot", others, BALLOT)):
        home, model = tmp_path / name, _Model()
        assert run(_hosted(home, _Model(), _frame(1, 30))) == []
        run(_restarted(home, model, 90, perceived("2", fact)))
        assert model.told == [words]


@pytest.mark.parametrize("after", [10, 3])
@pytest.mark.parametrize(("more", "when"), [(-1, ""), (0, ""), (1, "Day 1 00:01: ")])
@pytest.mark.parametrize("waits", [False, True])
def test_a_line_says_when_it_was_after_a_while(
    after: int, more: int, when: str, waits: bool
) -> None:
    """Also one that was put together earlier and still waits for a thought."""
    told, names = Told().dated_after(after * 60), NameBook(None, {})  # pyright: ignore[reportArgumentType]

    def look(at: int) -> Notice | None:
        return told.observed(Observation.model_validate(_look(at)["observation"]), names)

    look(30)
    told.heard(_facts(_opened(2, 60)), EntityId(OBSERVER))
    if waits:
        first = look(90)
        assert first is not None and first.words == BALLOT
    later = look(60 + (after + more) * 60)
    assert later is not None and later.words == f"{when}{BALLOT}"
    assert later.instead_of == (BALLOT if waits else "")


@pytest.mark.parametrize(("minutes", "when"), [(10, ""), (1, "Day 1 00:01: ")])
def test_a_seat_dates_a_line_after_the_minutes_it_is_given(
    tmp_path: Path, minutes: int, when: str
) -> None:
    """Lockstep and hosted, two minutes after the fact."""
    (line,) = _lockstep(
        tmp_path / "a", _look(30), _look(180, _opened(2, 60)), told_dated_after_minutes=minutes
    )
    assert line == f"{when}{BALLOT}"
    model = _Model()
    assert run(_hosted(tmp_path / "b", _Model(), _frame(1, 30))) == []
    run(_restarted(tmp_path / "b", model, 180, perceived("2", _opened(2, 60)), dated_after=minutes))
    assert model.told == [f"{when}{BALLOT}"]


def _facts(*facts: dict[str, Any]) -> list[PerceivedEvent]:
    return [PerceivedEvent.model_validate(fact) for fact in facts]


@pytest.mark.parametrize("answer_first", [False, True])
def test_what_my_own_request_led_to_is_not_told(answer_first: bool) -> None:
    """Whether the world's answer or the fact reaches me first."""
    told, names = Told(), NameBook(None, {})  # pyright: ignore[reportArgumentType]
    told.observed(Observation.model_validate(_look(30)["observation"]), names)
    mine = _facts(_posted(2, 60, request="8"))
    if answer_first:
        told.acted([EventId("2")])
        told.heard(mine, EntityId(OBSERVER))
    else:
        told.heard(mine, EntityId(OBSERVER))
        told.acted([EventId("2")])
    assert told.observed(Observation.model_validate(_look(60)["observation"]), names) is None
    told.heard(_facts(_opened(3, 90)), EntityId(OBSERVER))
    assert told.state.mine == ()
    after = told.observed(Observation.model_validate(_look(90)["observation"]), names)
    assert after is not None
    assert after.words == BALLOT


class _Talker(_Model):
    """Answers Bob's words, and does nothing at any other thought."""

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        nothing = await super().complete(request)
        return completion(SAY_TO_BOB) if "Bob said to me" in self.told[-1] else nothing


def _beside_bob(at: int, *facts: dict[str, Any]) -> dict[str, Any]:
    seen = _look(at, *facts)
    seen["observation"]["affordances"] = [_talk_to_bob(True)]
    return seen


def test_a_seat_knows_what_its_accepted_request_led_to(tmp_path: Path) -> None:
    """Lockstep and hosted. The request led to a notice that the seat perceives a step later."""
    model = _Talker()
    said, posted = spoke("2", speaker=BOB, at=60), _posted(4, 60, request="7")
    steps = [_look(30), _beside_bob(60, said), _look(90, posted), _look(120)]
    frames = [hello(), *steps, {"t": "bye"}]
    (tmp_path / "a").mkdir()
    status, fake = serve(tmp_path / "a", frames, model, accept=True, leads_to=("4",), controller=ON)
    assert (status, fake.kinds().count("submit"), len(model.told)) == (0, 1, 1)

    async def hosted() -> list[str]:
        link = Link(_welcome_at_scale(12), _framed(1, _beside_bob(30)))
        model = _Talker()
        runner = _runner(tmp_path / "b", ScriptedServer(link), model, FakeClock(), notice_told=True)
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in link.kinds(), "the join")
        await _settle()
        link.say(perceived("2", said), _framed(2, _beside_bob(60)))
        await until(lambda: "submit" in link.kinds(), "the reply")
        (submit,) = (frame for frame in link.sent if frame["t"] == "submit")
        answer = {"t": "result", "token": submit["token"], "action_id": "7"}
        link.say(json.dumps(answer | {"result": {"accepted": {"events": ["4"]}}}))
        await _settle()
        link.say(perceived("4", posted), _frame(3, 90))
        await _settle()
        await _stop(task)
        return model.told

    assert len(run(hosted())) == 1


def test_what_happened_before_i_first_looked_is_not_told() -> None:
    told, names = Told(), NameBook(None, {})  # pyright: ignore[reportArgumentType]
    told.observed(Observation.model_validate(_look(90)["observation"]), names)
    told.heard(_facts(_opened(2, 60)), EntityId(OBSERVER))
    assert told.observed(Observation.model_validate(_look(120)["observation"]), names) is None


def test_lateness_is_told_by_its_own_line_only(tmp_path: Path) -> None:
    late = {
        "employee": {"entity": OBSERVER, "entity_type": "person"},
        "employer": {"entity": ORG, "entity_type": "organization"},
        "shift": 0,
        "late_by": 720,
        "count": 1,
        "level": "notice",
        "absent": False,
    }
    fact = _fact(2, "late-for-shift", "WRONG", 60, about=(OBSERVER,), to="participants")
    fact["payload"] = {"event_type": "late-for-shift", "schema_version": 1, "payload": late}
    (line,) = _lockstep(tmp_path, _look(30), _look(60, fact), _look(90))
    assert "late for my shift" in line
    assert "WRONG" not in line


def test_a_run_that_starts_again_goes_on_with_what_waits(tmp_path: Path) -> None:
    before = (_look(30), _look(60, _opened(2, 60), asleep=True))
    after = (_look(90, asleep=True), _look(120), _look(150))
    whole = _lockstep(tmp_path / "whole", *before, *after)
    assert _lockstep(tmp_path / "cut", *before) == []
    assert _lockstep(tmp_path / "cut", *after, since="2") == whole
    assert BALLOT in whole[0]
    assert _saved(tmp_path / "whole")["told"] == _saved(tmp_path / "cut")["told"]


def test_the_log_counts_by_kind_what_was_told_and_how(tmp_path: Path) -> None:
    _lockstep(
        tmp_path,
        _look(30),
        _look(60, _opened(2, 60)),
        _look(90, _posted(3, 90), asleep=True),
        _look(120),
        _look(150, _opened(4, 150), asleep=True),
    )
    log = (tmp_path / "store" / "alice.decisions.jsonl").read_text(encoding="utf-8")
    last = [row for row in map(json.loads, log.splitlines()) if row["kind"] == "counters"][-1]
    assert last["told"] == {
        "ballot-opened": {"raised": 1, "told": 1, "waits": 1},
        "notice-published": {"joined": 1, "told": 1},
    }


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


def _framed(seq: int, seen: dict[str, Any]) -> str:
    head = {"t": "observation", "seq": seq, "revision": 1, "acted_through": None}
    return json.dumps(head | {"observation": seen["observation"]})


def _frame(seq: int, at: int, *, asleep: bool = False) -> str:
    return _framed(seq, _look(at, asleep=asleep))


async def _hosted(tmp_path: Path, model: _Model, *frames: str) -> list[str]:
    link = Link(_welcome_at_scale(12), frames[0])
    runner = _runner(tmp_path, ScriptedServer(link), model, FakeClock(), notice_told=True)
    task = asyncio.create_task(runner.run())
    await until(lambda: "join" in link.kinds(), "the join")
    await _settle()
    for frame in frames[1:]:
        link.say(frame)
        await _settle()
    await _stop(task)
    return model.told


def test_a_hosted_seat_is_told_once_and_keeps_what_a_night_holds_back(tmp_path: Path) -> None:
    tell = perceived("2", _opened(2, 60))
    first = _hosted(tmp_path / "a", _Model(), _frame(1, 30), tell, _frame(3, 60), _frame(4, 90))
    assert run(first) == [BALLOT]
    asleep = _hosted(tmp_path / "b", _Model(), _frame(1, 30), tell, _frame(3, 60, asleep=True))
    assert run(asleep) == []
    (line,) = run(_hosted(tmp_path / "b", _Model(), _frame(1, 90)))
    assert line.endswith(f"Day 1 00:01: {BALLOT}")


def test_a_hosted_seat_that_ends_before_it_looks_again_has_kept_what_it_heard(
    tmp_path: Path,
) -> None:
    tell = perceived("2", _opened(2, 60))
    assert run(_hosted(tmp_path, _Model(), _frame(1, 30), tell)) == []
    (line,) = run(_hosted(tmp_path, _Model(), _frame(1, 90)))
    assert BALLOT in line

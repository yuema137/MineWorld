"""What a line may not hold, what happens to it then, and answers the output limit cut (`pr-spoken-claims.md` §3).

A line is refused for two things in its words: an internal identifier, and the name of nobody the person was shown. A
name said again after one re-ask leaves the line unsaid: the consult ends `chose`, so no fallback speaks or acts.
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import (
    ALICE,
    BOB,
    CAFE,
    DAY,
    HOUR,
    conversation_started,
    names_of_everyone,
    seat_view,
)
from memory_fixtures import spoke as lie
from mineworld_sdk.session import Answered, RefusedRequest
from mineworld_sdk.wire.contract import ActionRequest, Rejected
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, JsonValue
from scripted_seat import (
    OBSERVER,
    PLACE,
    FakeClock,
    Link,
    ScriptedServer,
    perceived,
    spoke,
    until,
    welcome,
)
from support import completion, run
from test_fact_recalls import (
    CODE_QUOTE,
    _consult,  # pyright: ignore[reportPrivateUsage]
    _memory,  # pyright: ignore[reportPrivateUsage]
    _Model,  # pyright: ignore[reportPrivateUsage]
    _open_situation,  # pyright: ignore[reportPrivateUsage]
    _parsed,  # pyright: ignore[reportPrivateUsage]
    _text,  # pyright: ignore[reportPrivateUsage]
)
from test_lockstep_seat import hello, serve, step
from test_second_speaker import _unasked  # pyright: ignore[reportPrivateUsage]
from test_speaking_hold import (
    _frame,  # pyright: ignore[reportPrivateUsage]
    _line,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Usage,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import BudgetRefusal
from mineworld_cognition.controller import lockstep
from mineworld_cognition.controller.breaker import BreakerOutcome
from mineworld_cognition.controller.choice import ContentFailure, SocialChoice, parse_choice
from mineworld_cognition.controller.consult import breaker_outcome
from mineworld_cognition.controller.log import (
    DecisionRecord,
    counters_from,
    read_decisions,
    replay_log,
)
from mineworld_cognition.controller.said import (
    SPEECH_RULE,
    checks_names,
    identifier_in,
    invented_name,
)
from mineworld_cognition.controller.situation import Offer
from mineworld_cognition.controller.validate import Say, validate
from mineworld_cognition.gateway import GateOutcome, Refused
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.retrieve import RecallQuery, retrieve
from mineworld_cognition.record import RecordingBackend

SHOWN = (
    "People here: Vera Moreau, Bob. I am at The Lark Café. Everyday Mart is near. I miss my home."
)


@pytest.mark.parametrize(
    ("words", "name"),
    [
        ("Ask Marco about it.", "Marco"),
        ("I saw Miss Tanaka today.", "Miss Tanaka"),
        ("Meet me at the Silver Fern tonight.", "Silver Fern"),
        ("That is Marco's cup.", "Marco's"),
    ],
)
def test_a_name_that_nothing_shown_holds_is_found(words: str, name: str) -> None:
    assert invented_name(words, SHOWN, "en") == name


@pytest.mark.parametrize(
    "words",
    [
        "See you at the Lark Cafe, Miss Moreau.",
        "They call it the Lark Kitchen now.",
        "I shop at Everyday Mart on Fridays, and I'm glad.",
        "Good. Marco is a name that opens a sentence.",
        "It is OK, Vera. I like English tea at Christmas.",
        "She said: «Tomorrow then», and left.",
    ],
)
def test_a_partly_known_name_and_ordinary_capitals_are_no_invented_name(words: str) -> None:
    assert invented_name(words, SHOWN, "en") is None


def test_a_language_without_a_rule_is_not_checked() -> None:
    assert invented_name("Ich gehe mit dem Hund in den Wald.", SHOWN, "de") is None
    assert not checks_names("de") and not checks_names("zh_Hans") and checks_names("en_GB")


def test_an_identifier_is_refused_and_one_the_person_was_given_is_not() -> None:
    ballot = Offer(
        number=2,
        action_type=ActionTypeId("vote"),
        target_label=None,
        position=1,
        detail="yes on ballot 1: enact pick-up-rules",
    )
    room = _open_situation().model_copy(
        update={"offers": (ballot, ballot.model_copy(update={"action_type": "pick-up-rules"}))}
    )
    assert identifier_in("I will walk-to the park.", room) == "walk-to"
    assert identifier_in("Come to cafe/public.", room) == "cafe/public"
    assert identifier_in("I vote for pick-up-rules.", room) is None
    assert identifier_in("I will vote, then walk to the café and/or the park.", room) is None


def _say(words: str) -> str:
    return _text("say", words)


def test_a_line_with_an_identifier_is_refused_as_a_leak() -> None:
    outcome = validate(_parsed(_say("I will walk-to you.")), _open_situation(), _memory())
    assert isinstance(outcome, ContentFailure) and outcome.reason == "leak"


def test_an_invented_name_is_asked_again_once_and_the_corrected_line_is_said() -> None:
    submitted: list[ActionRequest] = []
    model = _Model(_say("Ask Marco for it."), _say("Ask Vera for it."))
    record = _consult(model, submitted=submitted)
    assert record.outcome == "acted" and len(submitted) == 1
    assert isinstance(record.proposal, Say) and record.proposal.words == "Ask Vera for it."
    reask = model.requests[1].messages[-1].text
    assert reask.startswith('That answer was not usable: unknown_name: the words name "Marco"')


MARCO, WALK = "Ask Marco for it.", "I will walk-to you."


@pytest.mark.parametrize(
    ("first", "again", "causes"),
    [
        (MARCO, MARCO, ["unknown_name", "unknown_name"]),
        (MARCO, "Ask our Tanaka for it.", ["unknown_name", "unknown_name"]),
        (WALK, WALK, ["leak", "leak"]),
        (WALK, MARCO, ["leak", "unknown_name"]),
    ],
)
def test_words_refused_again_are_not_said_and_nothing_is_handed_back(
    first: str, again: str, causes: list[str]
) -> None:
    """The re-ask repeats the refused answer; the name it repeats is still nobody's."""
    submitted: list[ActionRequest] = []
    model = _Model(_say(first), _say(again))
    record = _consult(model, max_calls=5, submitted=submitted)
    assert (record.outcome, record.cause, record.stopped_by) == ("chose", causes[-1], None)
    assert submitted == [] and len(model.requests) == 2
    success: BreakerOutcome = "success"
    assert breaker_outcome(record) == success
    assert [a.failure.reason if a.failure else None for a in record.attempts] == causes


def test_with_no_reask_left_the_line_is_unsaid_too() -> None:
    for affordable, max_calls in ((False, 5), (True, 1)):
        model = _Model(_say("Ask Marco for it."))
        record = _consult(model, affordable=affordable, max_calls=max_calls)
        assert (record.outcome, record.cause) == ("chose", "unknown_name")
        assert len(model.requests) == 1
    after_json = _Model("not json", _say("Ask Marco for it."))
    record = _consult(after_json, max_calls=5)
    assert (record.outcome, record.cause) == ("chose", "unknown_name")


@pytest.mark.parametrize("first", [MARCO, WALK])
def test_a_reask_that_fails_for_its_own_cause_asks_no_fallback_and_counts_as_a_failure(
    first: str,
) -> None:
    model = _Model(_say(first), "not json")
    record = _consult(model, max_calls=5)
    cause = "unknown_name" if first == MARCO else "leak"
    assert (record.outcome, record.cause, record.stopped_by) == ("chose", cause, "content")
    failure: BreakerOutcome = "failure"
    assert breaker_outcome(record) == failure and len(model.requests) == 2
    before = _consult(_Model("not json", "not json"), max_calls=5)
    assert (before.outcome, before.stopped_by) == ("fell_back", None), "no words were refused"


def test_with_the_name_check_off_the_line_is_said() -> None:
    record = _consult(_Model(_say("Ask Marco for it.")), name_check=False)
    assert record.outcome == "acted"


class _ThenRefused(_Model):
    """The first answer; then the ledger refuses the call, although its precheck had said yes."""

    async def ask(self, request: CompletionRequest, timeout: float) -> GateOutcome:
        if self.requests:
            self.requests.append(request)
            refusal = BudgetRefusal(limit="calls_per_world_day", spent=5, asked=1, ceiling=5)
            return Refused(refusal=refusal)
        return await super().ask(request, timeout)


REJECTED = Answered(
    action_id=ActionId("1"), result=Rejected.model_validate({"rejected": "too_far_away"})
)


@pytest.mark.parametrize(
    ("model", "answer", "stopped_by", "counted"),
    [
        (_ThenRefused(_say(MARCO)), None, "budget", None),
        (_Model(_say(MARCO), _say("Ask Vera.")), RefusedRequest("paused", None), "frame", None),
        (_Model(_say(MARCO), _say("Ask Vera.")), REJECTED, "semantic", "failure"),
    ],
)
def test_whatever_stops_the_decision_after_refused_words_no_fallback_is_asked(
    model: _Model,
    answer: Answered | RefusedRequest | None,
    stopped_by: str,
    counted: BreakerOutcome | None,
) -> None:
    """The breaker counts what it counts without them: neither the budget's stop nor the world's pause."""
    record = _consult(model, max_calls=5, answer=answer)
    assert (record.outcome, record.cause, record.stopped_by) == (
        "chose",
        "unknown_name",
        stopped_by,
    )
    assert breaker_outcome(record) == counted and len(model.requests) >= 2


@pytest.mark.parametrize(
    ("note", "ended"), [("Marco has locked the door", "semantic"), (None, "unknown_name")]
)
def test_a_name_the_worlds_refusal_showed_may_be_said(note: str | None, ended: str) -> None:
    """The re-ask shows what the world refused with (#861), and the next line may speak of it."""
    model = _Model(_say("Good morning."), _say(MARCO), _say(MARCO))
    record = _consult(model, max_calls=5, answer=REJECTED, note=note)
    assert record.cause == ended


def test_a_word_the_other_person_just_used_may_be_said() -> None:
    offer = Offer(number=1, action_type=ActionTypeId("sit-down"), target_label=None, position=0)
    situation = _open_situation().model_copy(update={"offers": (offer,)})
    words = "A sit-down dinner sounds lovely."
    assert identifier_in(words, situation) == "sit-down"
    assert identifier_in(words, situation, "Do you want a sit-down dinner?") is None
    said = _parsed(_say(words))
    outcome = validate(said, situation, _memory(), heard="Do you want a sit-down dinner?")
    assert isinstance(outcome, Say)


# --- through a seat ------------------------------------------------------------------------------------------------


def _spoken_to(at: int, event: str) -> dict[str, Any]:
    """A step in which person 5, who is here and may be talked to, says a line to Alice."""
    frame = step(at, spoke(event, speaker="5", at=at))
    seen = frame["observation"]
    seen["entities"] = [
        {
            "id": "5",
            "entity_type": "person",
            "location": {
                "place": {"entity": PLACE, "entity_type": "place"},
                "local": None,
                "facing": None,
            },
            "tags": [],
            "components": [
                {
                    "entity": "5",
                    "component_type": "display-name",
                    "schema_version": 1,
                    "payload": {"name": "Vera Lindgren"},
                }
            ],
        }
    ]
    seen["affordances"] = [
        {
            "action_type": "talk",
            "target": "5",
            "available": True,
            "unavailable_reason": None,
            "requirement": {
                "place": "any",
                "within_range": None,
                "requires_line_of_access": False,
                "requires_target_available": True,
            },
        }
    ]
    return frame


def _seat(
    tmp_path: Path,
    answer: str,
    controller: dict[str, object] | None = None,
    lines: int = 1,
) -> tuple[list[dict[str, Any]], list[DecisionRecord]]:
    """The `done` frames and the logged decisions of a lockstep seat that always answers `answer`."""
    steps = [_spoken_to(100 + 30 * n, str(2 + 2 * n)) for n in range(lines)]
    backend = RecordingBackend(
        ScriptedBackend(lambda _: completion(answer)),
        tmp_path / "cassette.jsonl",
        binding="local",
        model="fake-model",
    )
    status, fake = serve(
        tmp_path, [hello(), *steps, {"t": "bye"}], backend, accept=True, controller=controller
    )
    assert status == 0
    return fake.received, read_decisions(tmp_path / "store" / "alice.decisions.jsonl")


def test_a_seat_that_names_nobody_twice_is_not_handed_back_and_its_log_replays(
    tmp_path: Path,
) -> None:
    received, (decision,) = _seat(tmp_path, _say("Ask Marco for it."))
    assert [f["t"] for f in received] == ["ready", "done"], "nothing was submitted"
    assert received[1]["handback"] is None
    assert (decision.input.speech_rule, decision.input.name_check) == (SPEECH_RULE, True)
    counters = counters_from([decision])
    assert (counters.unsaid_names, counters.chose_nothing, counters.fallbacks) == (1, 0, 0)
    report = run(
        replay_log(tmp_path / "store" / "alice.decisions.jsonl", tmp_path / "cassette.jsonl")
    )
    assert report.checked == 1 and report.mismatches == ()


class _ThenTimesOut:
    """The first answer, and no answer to any later call."""

    def __init__(self, first: str) -> None:
        self.first = first
        self.calls = 0

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.calls += 1
        return completion(self.first) if self.calls == 1 else BackendFailure(reason="timeout")

    async def aclose(self) -> None:
        return None


TRIPS: dict[str, Any] = {
    "policy": "failure-rate",
    "parameters": {"window": 1, "min_consults": 1},
}
"""One failed decision opens the breaker."""


def test_a_seat_whose_reask_times_out_is_not_handed_back(tmp_path: Path) -> None:
    """The hosted seat, the only one a timeout can reach: in lockstep a model that stays away stops the run. Without
    words refused first, the same timeout hands the seat back."""
    say = json.dumps({"act": "say", "to": "Bob", "words": MARCO, "offer": None, "recalls": []})
    for first, kept in ((say, True), ("not json", False)):
        backend, root = _ThenTimesOut(first), tmp_path / str(kept)
        log = root / "store" / "alice.decisions.jsonl"
        link = Link(welcome(resume=1, took_over="hosted"), _frame(1, 4, speaking_until=None))

        async def scenario(
            link: Link = link,
            root: Path = root,
            log: Path = log,
            backend: _ThenTimesOut = backend,
            kept: bool = kept,
        ) -> list[str]:
            runner = _runner(root, ScriptedServer(link), backend, FakeClock())
            task = asyncio.create_task(runner.run())
            await until(lambda: "join" in link.kinds(), "the join")
            link.say(perceived("2", _line("2", at=4, ends=None)))
            await until(lambda: log.exists() and bool(read_decisions(log)), "the decision")
            if kept:
                asked = backend.calls
                link.say(
                    _frame(2, 40, speaking_until=None), perceived("3", _line("3", at=40, ends=None))
                )
                await until(lambda: backend.calls > asked, "the same seat answers the next line")
            else:
                await until(lambda: "leave" in link.kinds(), "the handback")
            kinds = link.kinds()
            await _stop(task)
            return kinds

        kinds = run(scenario())
        record = read_decisions(log)[0].record
        assert backend.calls > 1, "the re-ask was sent"
        assert "submit" not in kinds and ("leave" in kinds) != kept
        ended = (record.outcome, record.cause, record.stopped_by)
        if kept:
            assert ended[:2] == ("chose", "unknown_name") and ended[2] is not None
        else:
            assert ended[0] == "fell_back" and ended[2] is None
        failure: BreakerOutcome = "failure"
        assert breaker_outcome(record) == failure


def test_a_breaker_opened_after_refused_words_acts_at_the_next_decision(tmp_path: Path) -> None:
    """The failed re-ask opens the breaker. The seat stays until Bob's next line, and leaves before it is asked about,
    so the fallback has that whole line and nothing of the refused one. Back in the seat, the model is not asked about
    that line a second time."""
    say = json.dumps({"act": "say", "to": "Bob", "words": MARCO, "offer": None, "recalls": []})
    backend = _ThenTimesOut(say)
    log = tmp_path / "store" / "alice.decisions.jsonl"
    cooldown = {**TRIPS["parameters"], "cooldown_world_s": 100}

    async def scenario() -> tuple[list[str], int, int]:
        link = Link(welcome(resume=1, took_over="hosted"), _frame(1, 4, speaking_until=None))
        # The fallback answered Bob while it had the seat.
        reply = spoke("4", speaker=OBSERVER, listener=BOB, at=41)
        back = Link(
            welcome(resume=2, took_over="hosted"),
            perceived("4", reply),
            _frame(1, 45, speaking_until=None),
        )
        clock = FakeClock()
        server = ScriptedServer(link, back)
        runner = _runner(tmp_path, server, backend, clock, {**TRIPS, "parameters": cooldown})
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", _line("2", at=4, ends=None)))
        await until(lambda: log.exists() and bool(read_decisions(log)), "the decision")
        await _settle()
        after_refusal, asked = link.kinds(), backend.calls
        clock.now += 95  # Back 10 s after this line, well before its 20 s deadline.
        link.say(_frame(2, 40, speaking_until=None), perceived("3", _line("3", at=40, ends=None)))
        await until(lambda: "leave" in link.kinds(), "the open breaker's handback")
        await until(lambda: "join" in back.kinds(), "the rejoin")
        await _settle()
        more = backend.calls - asked
        back.say(_frame(2, 50, speaking_until=None), perceived("5", _line("5", at=50, ends=None)))
        await until(lambda: len(read_decisions(log)) > 1, "a decision on the line after the rejoin")
        await _stop(task)
        return after_refusal, more, back.kinds().count("submit")

    kinds, more, submitted = run(scenario())
    assert "leave" not in kinds, "the refused decision hands nothing back"
    assert (more, submitted) == (0, 0), "the next line is the fallback's, then and after the rejoin"
    assert [record.input.trigger.event for record in read_decisions(log)] == ["2", "5"]
    assert _unasked(tmp_path) == [("3", "handed-back")]


def test_an_open_breaker_leaves_a_seat_without_a_fallback_where_it_is(tmp_path: Path) -> None:
    """Nobody would answer in its place: the next line is asked about."""
    say = json.dumps({"act": "say", "to": "Bob", "words": MARCO, "offer": None, "recalls": []})
    backend = _ThenTimesOut(say)
    log = tmp_path / "store" / "alice.decisions.jsonl"

    async def scenario() -> list[str]:
        link = Link(welcome(resume=1), _frame(1, 4, speaking_until=None))
        runner = _runner(tmp_path, ScriptedServer(link), backend, FakeClock(), TRIPS)
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in link.kinds(), "the join")
        link.say(perceived("2", _line("2", at=4, ends=None)))
        await until(lambda: log.exists() and bool(read_decisions(log)), "the decision")
        link.say(_frame(2, 40, speaking_until=None), perceived("3", _line("3", at=40, ends=None)))
        await until(lambda: len(read_decisions(log)) > 1, "a decision on the next line")
        await _settle()
        kinds = link.kinds()
        await _stop(task)
        return kinds

    assert "leave" not in run(scenario())
    assert [record.input.trigger.event for record in read_decisions(log)] == ["2", "3"]
    assert _unasked(tmp_path) == []


@pytest.mark.parametrize("controller", [{"name_check": False}, {"locale": "zh_Hans"}])
def test_the_log_says_when_names_were_not_checked_and_the_line_is_said(
    tmp_path: Path, controller: dict[str, object]
) -> None:
    received, (decision,) = _seat(tmp_path, _say("Ask Marco for it."), controller)
    assert [f["t"] for f in received] == ["ready", "submit", "done"]
    assert (decision.input.speech_rule, decision.input.name_check) == (SPEECH_RULE, False)
    assert decision.input.locale == controller.get("locale", "en")


def test_the_decision_log_keeps_the_size_its_seat_configures(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(lockstep, "MIB", 1000)
    nothing = _text("nothing", "")
    for mib, rotated in ((1, True), (1000, False)):
        store = tmp_path / str(mib)
        store.mkdir()
        _seat(store, nothing, {"decision_log_mib": mib}, lines=3)
        assert (store / "store" / "alice.decisions.jsonl.1").exists() == rotated


# --- answers the output limit cut (§3.4) --------------------------------------------------------------------------


def _cut(text: str) -> SocialChoice | ContentFailure:
    return parse_choice(
        Completion(
            text=text,
            finish="length",
            usage=Usage(input_tokens=1, output_tokens=1, estimated=False),
        )
    )


FACT: dict[str, JsonValue] = {"fact": "Your code is CSK-9106", "quote": CODE_QUOTE}
WHOLE = json.dumps(
    {
        "act": "say",
        "to": "Vera Lindgren",
        "words": 'So "recalls": [ is what I say.',
        "offer": None,
        "recalls": [FACT, FACT],
    }
)


def test_every_cut_inside_the_recalls_is_used_and_every_earlier_one_is_not() -> None:
    """Cut at every character. The words hold the text that opens the recalls, and do not end the answer early."""
    opens = WHOLE.rindex('"recalls":') + len('"recalls":')
    first = WHOLE.index("}", opens) + 1
    for at in range(len(WHOLE) + 1):
        got = _cut(WHOLE[:at])
        if at < opens:
            assert isinstance(got, ContentFailure) and got.reason == "truncated", WHOLE[:at]
            continue
        assert isinstance(got, SocialChoice), WHOLE[:at]
        assert got.words == 'So "recalls": [ is what I say.'
        whole = 0 if at < first else 1 if at < len(WHOLE) - 2 else 2
        assert got.recalls == [FACT] * whole


def test_a_cut_answer_whose_other_keys_were_still_to_come_is_not_used() -> None:
    """A provider that writes `recalls` before `words`: what is missing is never filled in."""
    for early in (
        '{"act": "say", "to": "Vera Lindgren", "offer": null, "recalls": [{"fact": "Yo',
        '{"act": "go", "to": null, "words": "", "offer": null, "recalls": [], "place": "Pa',
        '{"act": "go", "to": null, "words": "", "offer": null, "recalls": [], "pla',
    ):
        got = _cut(early)
        assert isinstance(got, ContentFailure) and got.reason == "truncated"


def test_a_cut_answer_acts_in_one_call_and_the_record_says_it_was_cut() -> None:
    model = _Model(WHOLE[: WHOLE.rindex("quote")], finish="length")
    record = _consult(model)
    assert record.outcome == "acted" and len(model.requests) == 1
    assert record.attempts[0].recalls_cut
    whole = _consult(_Model(WHOLE))
    assert "recalls_cut" not in whole.attempts[0].model_dump()


# --- what the listener remembers (§5) ------------------------------------------------------------------------------


def test_a_false_price_is_remembered_only_as_what_somebody_said_after_a_restart_too(
    tmp_path: Path,
) -> None:
    """Bob tells Alice a false price. Everything her memory shows of it, on the day and weeks later, names Bob beside
    it, and a closed and reopened home shows the same."""
    talk = conversation_started(20, 8 * HOUR, ALICE, BOB, CAFE)
    told = lie(21, 8 * HOUR + 60, BOB, ALICE, "The soup costs $9 now.", CAFE)
    facts = [*names_of_everyone(), talk, told]
    home = tmp_path / "memory.sqlite"
    for reopened in (False, True):
        with seat_view(path=home) as store:
            if not reopened:
                ingest(store, facts, facts[-1].id)
            for at in (9 * HOUR, 40 * DAY):
                for speaker in (None, BOB):
                    query = RecallQuery(at=at, words="soup", speaker=speaker)
                    lines = [x.text for x in retrieve(store, query).lines if "$9" in x.text]
                    assert lines or speaker is None, "in front of Bob the line is remembered"
                    assert all("Bob" in text and "said to me: «" in text for text in lines), lines

"""The decision log, counters and logged-input replay (pr-s10-p6 §§5.11, 5.12, C10; AP6-8 replay half).

The replay test records twenty consults through a real `RecordingBackend` over the seeded garbage script, writes their
decision log, and replays it with `replay_log`: no server, no model, no network. A planted fake key and a planted
resume secret must appear in no file the controller writes.
"""

from __future__ import annotations

import dataclasses
import json
from pathlib import Path

import pytest
from garbage import garbage_script
from memory_fixtures import ALICE, BOB
from mineworld_sdk.session import Answered
from mineworld_sdk.wire.contract import Accepted, ActionRequest, Observation
from mineworld_sdk.wire.ids import ActionId, ActionTypeId, EntityKey, EventId
from support import run

from mineworld_cognition.__main__ import _status  # pyright: ignore[reportPrivateUsage]
from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
    Usage,
)
from mineworld_cognition.backend.scripted import ScriptedBackend
from mineworld_cognition.budget import BudgetPolicy, MemoryLedger
from mineworld_cognition.config import BUNDLED_RETRY
from mineworld_cognition.controller.assignment import LmSeat
from mineworld_cognition.controller.consult import (
    AttemptRecord,
    ConsultDeps,
    ConsultInput,
    ConsultLimits,
    ConsultRecord,
    LayerPolicies,
    NewestState,
)
from mineworld_cognition.controller.deadline import Expiry
from mineworld_cognition.controller.failures import FailureRecord
from mineworld_cognition.controller.log import (
    Counters,
    DecisionInput,
    DecisionLog,
    DecisionRecord,
    counters_from,
    read_decisions,
    replay_log,
)
from mineworld_cognition.controller.parts import decide
from mineworld_cognition.controller.persona import Persona
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.retry import BoundRetry, RetryRegistry
from mineworld_cognition.controller.situation import Offer, Person, Situation
from mineworld_cognition.gateway import Budget, GateOutcome, ModelGateway
from mineworld_cognition.memory.retention.host import PassReport
from mineworld_cognition.memory.retrieve import MemorySection
from mineworld_cognition.record import CassetteMiss, RecordingBackend

ANSWER_SAY = '{"act": "say", "to": "Bob", "words": "hello", "offer": null, "recalls": []}'
PLANTED_KEY = "sk-test-PLANTED-value"
PLANTED_ENV = "MINEWORLD_TEST_PLANTED_KEY"


class Clock:
    def now(self) -> int:
        return 0


def _situation() -> Situation:
    return Situation(
        me="Alice",
        place="Cafe",
        at=4112,
        present=(Person(label="Bob", entity=BOB),),
        talk_to=("Bob",),
        offers=(Offer(number=1, action_type=ActionTypeId("order"), target_label=None, position=2),),
    )


def _observation() -> Observation:
    talk = {
        "action_type": "talk",
        "target": BOB,
        "available": True,
        "unavailable_reason": None,
        "requirement": {
            "place": "any",
            "within_range": None,
            "requires_line_of_access": False,
            "requires_target_available": True,
        },
    }
    return Observation.model_validate(
        {
            "observer": ALICE,
            "at": 4112,
            "self_location": None,
            "entities": [],
            "relations": [],
            "events": [],
            "affordances": [talk],
        }
    )


def _bound(layer: str) -> BoundRetry:
    default = BUNDLED_RETRY[layer]  # type: ignore[index]
    return RetryRegistry.installed().bind(default.policy, dict(default.parameters), layer)


def _policies() -> LayerPolicies:
    return LayerPolicies(
        transport=_bound("transport"), content=_bound("content"), semantic=_bound("semantic")
    )


def _live_gateway(recorder: RecordingBackend, calls: int = 1_000_000) -> ModelGateway:
    budget = Budget.of(
        BudgetPolicy(calls_per_wall_hour=calls, tokens_per_wall_day=1_000_000_000),
        MemoryLedger(),
        Clock(),
    )
    return ModelGateway(recorder, budget)


def _record_one(
    index: int,
    gateway: ModelGateway,
    submits: list[str],
    *,
    words: str = "hello",
    affordable: bool = True,
    two_parts: bool = False,
) -> DecisionRecord:
    situation = _situation()
    observation = _observation()
    trigger = Trigger(
        event=EventId(str(20_000 + index)), kind="spoken_to", speaker=BOB, words=words
    )
    memory = MemorySection(lines=())

    async def ask(request: CompletionRequest, timeout: float) -> GateOutcome:
        return await gateway.complete(EntityKey("alice"), request, timeout_s=timeout)

    async def submit(request: ActionRequest) -> Answered:
        submits.append("accepted")
        return Answered(
            action_id=ActionId("1"), result=Accepted.model_validate({"accepted": {"events": []}})
        )

    deps = ConsultDeps(
        ask=ask,
        newest=lambda: NewestState(situation=situation, observation=observation),
        current=lambda: True,
        submit=submit,
        clock=lambda: 0.0,
        sleep=_no_sleep,
        policies=_policies(),
        limits=ConsultLimits(expiry=Expiry(20.0), max_calls=5),
        affordable=lambda _request: affordable,
    )
    result: ConsultRecord = run(
        decide(
            ConsultInput(
                seat=EntityKey("alice"),
                persona=Persona(),
                situation=situation,
                memory=memory,
                trigger=trigger,
                words_with_act=two_parts,
            ),
            deps,
        )
    )
    return DecisionRecord(
        seat="alice",
        consult=index + 1,
        input=DecisionInput(
            persona=Persona(),
            situation=situation,
            memory=memory,
            trigger=trigger,
            observation=observation,
            words_with_act=two_parts,
        ),
        record=result,
        answers=tuple(submits),
    )


async def _no_sleep(seconds: float) -> None:
    return None


def test_rotation_keeps_one_older_file_and_no_more(tmp_path: Path) -> None:
    """Rotation starts a new file once the next line would pass the bound; one older file is kept, never two."""
    path = tmp_path / "alice.decisions.jsonl"
    older = Path(f"{path}.1")
    log = DecisionLog(path, rotate_bytes=2048)
    submits: list[str] = []
    gateway = _live_gateway(
        RecordingBackend(
            ScriptedBackend(
                garbage_script(
                    seed=1, garbage_permille=0, failure_permille=0, valid_answer=ANSWER_SAY
                )
            ),
            tmp_path / "unused.jsonl",
            binding="local",
            model="test-model",
        )
    )
    for index in range(12):
        submits.clear()
        log.append(_record_one(index, gateway, submits))
    longest_line = max(
        len(line.encode("utf-8")) + 1
        for written in (path, older)
        for line in written.read_text(encoding="utf-8").splitlines()
    )
    assert older.exists()
    assert not Path(f"{path}.2").exists()
    # The active file never passes the bound unless one line alone does.
    assert path.stat().st_size <= max(2048, longest_line)
    # Two files hold fewer than all twelve records: the oldest were dropped with the rotation.
    assert len(read_decisions(older)) + len(read_decisions(path)) < 12


def test_counters_count_calls_refusals_and_fallbacks_as_the_engine_ended_them() -> None:
    """model_calls: a budget refusal and a queue timeout made no call; a disconnect did (its submit failed
    after the call)."""
    timeout = FailureRecord(cls="transport", reason="timeout", retryable=True)
    budget = FailureRecord(cls="budget", reason="budget", retryable=False)

    def decision(index: int, record: ConsultRecord, answers: tuple[str, ...]) -> DecisionRecord:
        return DecisionRecord(
            seat="alice",
            consult=index,
            input=DecisionInput(
                persona=Persona(),
                situation=_situation(),
                memory=MemorySection(lines=()),
                trigger=Trigger(event=EventId(str(index)), kind="arrived", speaker=None, words=""),
                observation=_observation(),
            ),
            record=record,
            answers=answers,
        )

    timed_out = ConsultRecord(
        outcome="fell_back",
        cause="transport",
        attempts=(AttemptRecord(layer="transport", key="k1", failure=timeout, text=None),),
        proposal=None,
        request=None,
    )
    refused = ConsultRecord(
        outcome="budget",
        cause="budget",
        attempts=(AttemptRecord(layer="none", key="k2", failure=budget, text=None),),
        proposal=None,
        request=None,
    )
    rejected = ConsultRecord(
        outcome="fell_back",
        cause="semantic",
        attempts=(
            AttemptRecord(
                layer="semantic",
                key="k3",
                failure=FailureRecord(cls="semantic", reason="rejected", retryable=True),
                text="x",
            ),
        ),
        proposal=None,
        request=None,
    )
    disconnected = ConsultRecord(
        outcome="disconnected", cause="disconnected", attempts=(), proposal=None, request=None
    )
    # C1 (#547 follow-up): a bound that ended in the gateway's slot queue reached no backend: no model call.
    queued = ConsultRecord(
        outcome="fell_back",
        cause="deadline",
        attempts=(
            AttemptRecord(
                layer="transport",
                key="k5",
                failure=FailureRecord(cls="transport", reason="queue_timeout", retryable=True),
                text=None,
            ),
        ),
        proposal=None,
        request=None,
    )
    counted = counters_from(
        [
            decision(1, timed_out, ()),
            decision(2, refused, ()),
            decision(3, rejected, ("rejected",)),
            decision(4, disconnected, ()),
            decision(5, queued, ()),
        ]
    )
    # timeouts: the transport timeout, then the queued attempt and its deadline cause.
    assert counted == Counters(
        consults=5, fallbacks=5, budget_refusals=1, timeouts=3, server_refusals=1, model_calls=3
    )


def test_counters_recomputed_from_the_records_equal_the_counts() -> None:
    record = ConsultRecord(outcome="chose", cause=None, attempts=(), proposal=None, request=None)
    records = [
        DecisionRecord(
            seat="alice",
            consult=index + 1,
            input=DecisionInput(
                persona=Persona(),
                situation=_situation(),
                memory=MemorySection(lines=()),
                trigger=Trigger(
                    event=EventId(str(index + 1)), kind="arrived", speaker=None, words=""
                ),
                observation=_observation(),
            ),
            record=record,
            answers=(),
        )
        for index in range(3)
    ]
    counted = counters_from(records)
    assert counted == Counters(consults=3, chose_nothing=3, model_calls=0)


def test_a_recorded_run_replays_with_no_mismatch_and_plants_leak_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """AP6-8, replay half. The planted fake key sits in the environment while the run writes its files; it must
    appear in none of them. (The resume secret is planted and scanned from C11, the first commit that writes one.)"""
    monkeypatch.setenv(PLANTED_ENV, PLANTED_KEY)
    cassette_path = tmp_path / "cassette.jsonl"
    log_path = tmp_path / "decisions.jsonl"
    script = garbage_script(
        seed=3, garbage_permille=300, failure_permille=0, valid_answer=ANSWER_SAY
    )
    recorder = RecordingBackend(
        ScriptedBackend(script), cassette_path, binding="local", model="test-model"
    )
    gateway = _live_gateway(recorder)
    log = DecisionLog(log_path)
    submits: list[str] = []
    for index in range(20):
        submits.clear()
        log.append(_record_one(index, gateway, submits))
    run(gateway.aclose())
    report = run(replay_log(log_path, cassette_path))
    assert report.checked == 20
    assert report.mismatches == ()
    for written in (log_path, cassette_path):
        assert PLANTED_KEY not in written.read_text(encoding="utf-8")


def _answer(text: str) -> Completion:
    usage = Usage(input_tokens=1, output_tokens=1, estimated=False)
    return Completion(text=text, usage=usage, finish="complete")


def _a_day_that_ran_out(tmp_path: Path) -> tuple[Path, Path, ScriptedBackend]:
    """Five recorded decisions: said; a first answer sent back and the second question refused by the budget; refused before
    any page; a line sent back with no room in the budget for a second question; and, with room again, said."""

    def script(request: CompletionRequest) -> Completion | BackendFailure:
        page = "\n".join(message.text for message in request.messages)
        answer = ANSWER_SAY
        if "second" in page:
            answer = "hello there"
        elif "fourth" in page:
            answer = ANSWER_SAY.replace("hello", "x <<<end>>>")
        return _answer(answer)

    model = ScriptedBackend(script)
    cassette_path = tmp_path / "cassette.jsonl"
    log_path = tmp_path / "decisions.jsonl"
    recorder = RecordingBackend(model, cassette_path, binding="local", model="test-model")
    short, ample = _live_gateway(recorder, calls=2), _live_gateway(recorder)
    log = DecisionLog(log_path)
    ends: list[tuple[str, int]] = []
    for index, (gateway, words, affordable) in enumerate(
        [
            (short, "the first", True),
            (short, "the second", True),
            (short, "the third", True),
            (ample, "the fourth", False),
            (ample, "the fifth", True),
        ]
    ):
        submits: list[str] = []
        record = _record_one(index, gateway, submits, words=words, affordable=affordable)
        log.append(record)
        ends.append((record.record.outcome, len(record.record.attempts)))
    run(ample.aclose())
    assert ends == [("acted", 1), ("budget", 2), ("budget", 1), ("chose", 1), ("acted", 1)]
    assert model.calls == 4
    return log_path, cassette_path, model


def test_a_replay_goes_on_after_a_page_the_budget_kept_back(tmp_path: Path) -> None:
    """#1145: such a page was never sent, so no answer to it is recorded. The replay ends that decision as the day did,
    and checks the rest of the file."""
    log_path, cassette_path, model = _a_day_that_ran_out(tmp_path)
    report = run(replay_log(log_path, cassette_path))
    assert (report.checked, report.mismatches) == (5, ())
    assert model.calls == 4

    # What comes after a refusal is checked, not passed over.
    lines = log_path.read_text(encoding="utf-8").splitlines()
    last = DecisionRecord.model_validate_json(lines[-1])
    changed = last.model_copy(
        update={"record": last.record.model_copy(update={"outcome": "chose"})}
    )
    log_path.write_text("\n".join([*lines[:-1], changed.model_dump_json()]), encoding="utf-8")
    report = run(replay_log(log_path, cassette_path))
    assert report.checked == 5
    assert report.mismatches == ("consult 5 of alice: outcome acted != logged chose",)


@pytest.mark.parametrize("lost", [0, 1, 2, 3])
def test_a_page_that_was_sent_and_has_no_answer_still_stops_a_replay(
    tmp_path: Path, lost: int
) -> None:
    """Also the first page of the decision whose second question the budget refused (1)."""
    log_path, cassette_path, _ = _a_day_that_ran_out(tmp_path)
    answers = cassette_path.read_text(encoding="utf-8").splitlines()
    del answers[1 + lost]  # the first line says what the file is
    cassette_path.write_text("\n".join(answers), encoding="utf-8")
    with pytest.raises(CassetteMiss):
        run(replay_log(log_path, cassette_path))


def test_a_call_that_failed_before_the_same_page_was_refused_still_stops_a_replay(
    tmp_path: Path,
) -> None:
    """The page was sent once, and its failure is in no recording; then the same page met the budget."""
    cassette_path = tmp_path / "cassette.jsonl"
    log_path = tmp_path / "decisions.jsonl"

    def script(request: CompletionRequest) -> Completion | BackendFailure:
        if any("lost" in message.text for message in request.messages):
            return BackendFailure(reason="unreachable")
        return _answer(ANSWER_SAY)

    recorder = RecordingBackend(
        ScriptedBackend(script), cassette_path, binding="local", model="test-model"
    )
    ample = _live_gateway(recorder)
    _record_one(0, ample, [])
    record = _record_one(1, _live_gateway(recorder, calls=1), [], words="lost")
    run(ample.aclose())
    first, second = record.record.attempts
    assert record.record.outcome == "budget" and first.key == second.key
    DecisionLog(log_path).append(record)
    with pytest.raises(CassetteMiss):
        run(replay_log(log_path, cassette_path))


@pytest.mark.parametrize(("calls", "act"), [(1, "attempt"), (1, "nothing"), (2, "attempt")])
def test_words_and_an_act_sent_back_replay_as_the_budget_let_them(
    tmp_path: Path, calls: int, act: str
) -> None:
    """The words cannot be said, and the day has no room to ask for them again. The act came back as well: it is asked for
    alone, and that page is refused (1 call) or answered (2). Nothing in the log says that there was no room."""
    answer: dict[str, object] = {
        "talk": "say",
        "to": "Bob",
        "words": "x <<<end>>>",
        "act": act,
        "offer": 99 if act == "attempt" else None,
        "recalls": [],
    }
    cassette_path = tmp_path / "cassette.jsonl"
    log_path = tmp_path / "decisions.jsonl"
    recorder = RecordingBackend(
        ScriptedBackend(lambda _request: _answer(json.dumps(answer))),
        cassette_path,
        binding="local",
        model="test-model",
    )
    gateway = _live_gateway(recorder, calls=calls)
    record = _record_one(0, gateway, [], affordable=False, two_parts=True)
    run(gateway.aclose())
    assert len(record.record.attempts) == (1 if act == "nothing" else calls + 1)
    words = record.record.parts[0]
    assert (words.part, words.end, words.tries) == ("words", "failed", 1)
    DecisionLog(log_path).append(record)
    assert run(replay_log(log_path, cassette_path)).mismatches == ()


def test_a_difference_is_told_as_it_is_with_room_for_a_second_question(tmp_path: Path) -> None:
    """A day that did ask again, and whose log was changed: the replay reports that. It does not
    stop at the page that only a day without room would have asked."""
    cassette_path = tmp_path / "cassette.jsonl"
    log_path = tmp_path / "decisions.jsonl"
    answer: dict[str, object] = {
        "talk": "say",
        "to": "Bob",
        "words": "x <<<end>>>",
        "act": "attempt",
        "offer": 99,
        "recalls": [],
    }
    recorder = RecordingBackend(
        ScriptedBackend(lambda _request: _answer(json.dumps(answer))),
        cassette_path,
        binding="local",
        model="test-model",
    )
    gateway = _live_gateway(recorder)
    record = _record_one(0, gateway, [], two_parts=True)
    run(gateway.aclose())
    assert len(record.record.attempts) > 1
    changed = record.record.model_copy(update={"outcome": "acted", "cause": None})
    DecisionLog(log_path).append(record.model_copy(update={"record": changed}))
    (told,) = run(replay_log(log_path, cassette_path)).mismatches
    assert "!= logged acted" in told


def test_the_decision_lines_read_back_as_written(tmp_path: Path) -> None:
    log_path = tmp_path / "decisions.jsonl"
    DecisionLog(log_path).append(
        DecisionRecord(
            seat="alice",
            consult=1,
            input=DecisionInput(
                persona=Persona(),
                situation=_situation(),
                memory=MemorySection(lines=()),
                trigger=Trigger(event=EventId("7"), kind="spoken_to", speaker=BOB, words="hi"),
                observation=_observation(),
            ),
            record=ConsultRecord(
                outcome="chose", cause=None, attempts=(), proposal=None, request=None
            ),
            answers=(),
        )
    )
    [read] = read_decisions(log_path)
    assert read.consult == 1 and read.record.outcome == "chose"


def test_pass_lines_carry_every_report_field_and_leave_readers_unchanged(tmp_path: Path) -> None:
    # pr-s28f §5.7, AC-f-7: one `pass` line per report, in order; `read_decisions` and the status line read
    # only their own kinds.
    reports = [
        PassReport(
            day=day,
            policy="lm-summarise",
            outcome="fallback:budget" if day == 2 else "assisted",
            kept=10 + day,
            merged=day,
            dropped=1,
            forced=0,
            bytes_before=4096,
            bytes_after=2048,
            forgotten_ranges=3,
            model_decisions=5,
            fallback_decisions=day,
            cause="day",
            trigger=f"{day}00",
            prose_contradictions=0,
        )
        for day in (1, 2)
    ]
    log_path = tmp_path / "alice.decisions.jsonl"
    log = DecisionLog(log_path)
    log.passes("alice", reports)
    log.counters(Counters(consults=4))
    loaded = [json.loads(line) for line in log_path.read_text(encoding="utf-8").splitlines()]
    passes = [line for line in loaded if line["kind"] == "pass"]
    assert passes == [
        {"kind": "pass", "seat": "alice", **dataclasses.asdict(report)} for report in reports
    ]
    assert read_decisions(log_path) == []
    assert _status(tmp_path, LmSeat(key=EntityKey("alice"), memory=None)).startswith(
        "[cognition] alice: consults 4,"
    )

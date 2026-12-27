"""A person keeps their own reason (`pr-da-words-and-act.md` D-DA-2, T-11; `ARC-402`; `[controller] keep_reasons`).

```text
shown     when the walk ends, beside an item they hold, beside the memory of the act; in both forms of the answer
felt      without a reason: how they felt then, or nothing at the first value. The Controller writes none
goes      the walk's once a model has answered the prompt that told it, or with the next walk; the item's with the item
kept      a stop, a kill, a model that is down, a thought that is interrupted and a night lose nothing
private   no request, no fact and no other prompt holds it; it supports no claim and makes no name known
off       nothing changes: requests, state files, memory and logs
```
"""

from __future__ import annotations

import asyncio
import json
import shutil
import sqlite3
from pathlib import Path
from typing import Any

import pytest
import test_lockstep_seat
from memory_fixtures import seat_view
from mineworld_sdk.wire.contract import ActionRequest, Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, WorldInstanceId
from reasons_town import (
    BOB,
    FELT,
    FORMS,
    ON,
    ONE_ACT,
    STREET,
    TO_EAT,
    TWO_PARTS,
    Hosted,
    Model,
    Town,
    answer,
    bob_says,
    bought_row,
    handed,
    heard_row,
    notice,
    resumed,
    seen,
    sold,
    step,
    walk_started,
)
from scripted_seat import OBSERVER, spoke
from support import completion, run
from test_lockstep_seat import INSTANCE, hello, serve
from test_speaking_hold import _settle  # pyright: ignore[reportPrivateUsage]

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.controller import recollection
from mineworld_cognition.controller.choice import SocialChoice, parse_choice
from mineworld_cognition.controller.log import DecisionRecord, read_decisions, replay_log
from mineworld_cognition.controller.parts_choice import PartsChoice, parse_parts
from mineworld_cognition.controller.reason_keeper import ReasonKeeper, ReasonsState
from mineworld_cognition.controller.reasons import HOLDING_BYTES, Got, Sending, ToldReasons
from mineworld_cognition.inspect.claims.shown import Sources
from mineworld_cognition.inspect.recollected import (
    _pages,  # pyright: ignore[reportPrivateUsage]
)
from mineworld_cognition.memory import MemoryHome, StoreIdentity, ingest
from mineworld_cognition.memory.provenance import (
    LINE_REASON_BYTES,
    WHY_MAX_CHARS,
    Chosen,
    Reason,
    chosen,
    keep,
    reasons,
)
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import (
    LINE_BYTES,
    REASONS_BYTES,
    MemorySection,
    SectionLine,
    with_reasons,
)
from mineworld_cognition.record import RecordingBackend

HOME = WorldInstanceId(INSTANCE)
ARRIVED = "I have arrived at High Street."
CAME = f"{ARRIVED} I came to get something to eat."
BYE = {"t": "bye"}
FIXTURES = Path(__file__).parent / "fixtures"
SWITCHES_OFF = FIXTURES / "switches_off_interrupted.json"
both_forms = pytest.mark.parametrize("form", [ONE_ACT, TWO_PARTS])


@pytest.fixture(autouse=True)
def town(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(test_lockstep_seat, "FakeRun", Town)


def _sets_out(at: int = 30, event: str = "2", **what: Any) -> dict[str, Any]:  # noqa: ANN401
    """Bob greets me, and that is when I decide."""
    return step(at, bob_says(event, at), **what)


def _serve(tmp_path: Path, form: str, model: Model, *frames: dict[str, Any], **more: Any) -> Any:  # noqa: ANN401
    tmp_path.mkdir(exist_ok=True)
    first = [] if frames[0]["t"] == "hello" else [hello()]
    controller = more.pop("controller", FORMS[form])
    return serve(tmp_path, [*first, *frames, BYE], model, controller=controller, **more)


def _home(tmp_path: Path) -> Path:
    (home,) = (tmp_path / "store").rglob("memory.sqlite")
    return home


def _log(tmp_path: Path) -> Path:
    return tmp_path / "store" / "alice.decisions.jsonl"


# ── Shown ─────────────────────────────────────────────────────────────────────────────────────────


@both_forms
def test_a_walk_ends_with_the_reason_i_set_out_for_and_says_it_once(
    tmp_path: Path, form: str
) -> None:
    model = Model(form, answer(form, "walk", TO_EAT))
    _serve(
        tmp_path,
        form,
        model,
        _sets_out(),
        step(60, walking=True),
        step(90, place=STREET),
        step(120, bob_says("200", 120), place=STREET),
    )
    assert model.happened[1] == CAME
    assert "I came" not in model.prompts[2], "told once"
    assert f"I set out walking ({TO_EAT})" in model.prompts[1], "beside the memory of the act"
    assert f"I set out walking ({TO_EAT})" in model.prompts[2], "and there it stays"


@pytest.mark.parametrize(
    ("why", "felt", "line"),
    [
        ("I am hungry.", FELT, f'{ARRIVED} I came for this reason: "I am hungry".'),
        ("To  see\nBob.", FELT, f"{ARRIVED} I came to see Bob."),
        (None, FELT, f"{ARRIVED} I felt famished when I set out."),
        ("  ", FELT, f"{ARRIVED} I felt famished when I set out."),
        ("...", FELT, f"{ARRIVED} I felt famished when I set out."),
        (None, {"ok": 0}, ARRIVED),
        (None, None, ARRIVED),
        ({"not": "words"}, None, ARRIVED),
    ],
    ids=[
        "a sentence",
        "two lines",
        "felt",
        "blank",
        "dots",
        "first value",
        "no record",
        "no string",
    ],
)
@both_forms
def test_the_words_are_mine_and_without_them_it_says_how_i_felt(
    tmp_path: Path, form: str, why: object, felt: dict[str, int] | None, line: str
) -> None:
    model = Model(form, answer(form, "walk", why))
    _serve(tmp_path, form, model, _sets_out(felt=felt), step(60, place=STREET))
    assert model.happened[1] == line


@pytest.mark.parametrize(
    "why",
    [
        "because Bob told me to",
        "the shop is closed today",
        "to eat. The shop is closed today",
        "to eat) The shop is closed today (",
        "to eat; the shop is closed today",
        "to eat, the shop is closed today",
        "to eat - the shop is closed today",
        "to eat — the shop is closed today",
        "to eat … the shop is closed today",
        "to eat/the shop is closed today",
    ],
)
@both_forms
def test_what_a_reason_says_of_the_world_reads_as_my_word_wherever_it_stands(
    tmp_path: Path, form: str, why: str
) -> None:
    model = Model(form, answer(form, "buy", why), answer(form, "walk", why))
    after = step(90, bob_says("300", 90), place=STREET, bread=1)
    second = step(60, bob_says("150", 60), bread=1)
    _serve(tmp_path, form, model, _sets_out(), second, after)
    prompt = model.prompts[-1]
    assert f'I came for this reason: "{why}".' in prompt
    assert f'Bread (I got it for this reason: "{why}").' in prompt
    assert prompt.count(f'(my reason then: "{why}")') == 2
    assert prompt.count(why) == 4


@pytest.mark.parametrize("why", ["to meet Bob at 12:30", "to pay the $7.35 I owe him"])
def test_a_plain_purpose_is_said_plainly(why: str) -> None:
    assert Reason(why=why).said("I came", "when I set out") == f"I came {why}"


def test_a_walk_that_ended_elsewhere_does_not_say_i_came(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    _serve(tmp_path, ONE_ACT, model, _sets_out(), step(60))
    assert (
        model.happened[1] == "I stopped walking at Bakery. I had set out to get something to eat."
    )


@both_forms
def test_an_item_i_hold_keeps_its_reason_until_it_is_gone(tmp_path: Path, form: str) -> None:
    model = Model(form, answer(form, "buy", "to have for lunch"))
    _serve(
        tmp_path,
        form,
        model,
        _sets_out(),
        step(60, bob_says("200", 60), bread=1),
        step(90, bob_says("202", 90), bread=0),
        # Another loaf, which Bob gave me: it is not the one I bought.
        step(120, handed("204", 120, BOB), bob_says("206", 120), bread=1),
    )
    line = "I still have: Bread (I got it to have for lunch)."
    assert [line in prompt for prompt in model.prompts] == [False, True, False, False]
    # One act, three facts at most, and one of them carries the reason.
    assert model.prompts[1].count("(to have for lunch)") == 1
    assert "I bought" in next(x for x in model.prompts[1].splitlines() if "(to have" in x)


def test_a_line_i_said_shows_a_reason_but_never_a_feeling(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "say", "to be friendly"), answer(ONE_ACT, "say"))
    _serve(
        tmp_path,
        ONE_ACT,
        model,
        _sets_out(felt=FELT),
        _sets_out(60, "150", felt=FELT),
        _sets_out(90, "250", felt=FELT),
    )
    mine = [line for line in model.prompts[2].splitlines() if "I said to Bob" in line]
    assert [line.endswith("(to be friendly)") for line in mine] == [True, False]
    assert "famished then" not in model.prompts[2]


def test_an_item_i_give_away_brings_no_reason_for_the_ones_i_keep(tmp_path: Path) -> None:
    """`items-transferred` is stated for a gift of mine too."""
    keeper = ReasonKeeper()
    observation = Observation.model_validate(seen(30, bread=2))
    request = ActionRequest.model_validate(
        {
            "actor": OBSERVER,
            "action_type": "give",
            "target": BOB,
            "actor_location": None,
            "payload": {"action_type": "give", "payload": {}},
        }
    )
    sending = Sending(request, "to cheer Bob up", invented=False, recalls=(), speech=False)
    keeper.accepted(sending, [EventId("100")], ToldReasons(), observation, "en", 1)
    gift = PerceivedEvent.model_validate(handed("100", 30, giver=OBSERVER, to=BOB))
    with seat_view() as store:
        keeper.heard([gift], EntityId(OBSERVER), store)
    assert keeper.state.got == ()


def test_a_reason_never_takes_the_place_of_a_memory(tmp_path: Path) -> None:
    """Twenty purchases while Bob talks: the memories are the same with reasons as without, and the reasons beside them
    keep their own bound, the newest first."""
    shown: list[list[SectionLine]] = []
    for name, why in (("with", "to have for lunch with Bob"), ("without", None)):
        model = Model(ONE_ACT, *[answer(ONE_ACT, "buy", why)] * 20)
        frames = [step(30 * n, bob_says(str(100 * n - 50), 30 * n)) for n in range(1, 21)]
        _serve(tmp_path / name, ONE_ACT, model, *frames)
        shown.append(list(read_decisions(_log(tmp_path / name))[-1].input.memory.lines))
    reasoned, plain = shown
    assert [line.text for line in reasoned] == [line.text for line in plain]
    beside = [line for line in reasoned if line.reason is not None]
    room = sum(len(line.shown.encode()) - len(line.text.encode()) for line in beside)
    assert beside and room <= REASONS_BYTES
    bought = [line for line in reasoned if "I bought" in line.text]
    assert bought[: len(beside)] == beside, "the newest stand first in the last day"


@both_forms
def test_a_reason_stands_beside_the_row_that_replaces_my_memory_of_the_act(
    tmp_path: Path, form: str
) -> None:
    """With the world's own memory of me (`ARC-405`) a purchase is told under "What I did and know" and no longer under
    "The last day". Its reason goes with it, and is said once."""
    model = Model(form, answer(form, "buy", "to have for lunch"))
    row = bought_row("100", 30)
    _serve(tmp_path, form, model, _sets_out(), step(60, bob_says("200", 60), bread=1, known=[row]))
    prompt = model.prompts[1]
    day, known = prompt.index("The last day:"), prompt.index("What I did and know:")
    line = "Day 1 00:00: I bought Bread for 200. (to have for lunch)"
    assert day < known < prompt.index(line) < prompt.index("WHAT JUST HAPPENED")
    assert prompt.count("(to have for lunch)") == 1 and prompt.count("I bought Bread") == 1
    assert "I still have: Bread (I got it to have for lunch)." in prompt


def test_reasons_come_after_the_recollection_and_cost_it_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Both switched on, on a page too small for every row: the same memories and the same rows with reasons as without,
    and the reasons over and above the page, within their own 640 bytes. Put in first, they would push rows out."""

    def life(name: str, why: str | None) -> MemorySection:
        model = Model(ONE_ACT, *[answer(ONE_ACT, "buy", why)] * 6)
        frames = [
            step(
                30 * n,
                bob_says(str(100 * n - 50), 30 * n),
                known=[heard_row(m) for m in range(8)]
                + [bought_row(str(100 * m), 30 * m) for m in range(1, n)],
            )
            for n in range(1, 7)
        ]
        _serve(tmp_path / name, ONE_ACT, model, *frames)
        return read_decisions(_log(tmp_path / name))[-1].input.memory

    def rows(section: MemorySection) -> list[SectionLine]:
        return [line for line in section.lines if line.level == recollection.KEY]

    def size(section: MemorySection) -> int:
        return len(section.render().encode())

    roomy = life("roomy", None)
    page = size(roomy) - 100
    monkeypatch.setattr(recollection, "MEMORY_BYTES", page)
    reasoned, plain = life("with", "to have for lunch with Bob"), life("without", None)
    assert 5 < len(rows(plain)) < len(rows(roomy)), "some rows gave way, and none of my purchases"
    assert [line.text for line in reasoned.lines] == [line.text for line in plain.lines]
    beside = [line.text for line in rows(reasoned) if line.reason is not None]
    assert beside == [line.text for line in rows(reasoned) if line.mine] and len(beside) == 5
    assert size(plain) <= page < size(reasoned) <= page + REASONS_BYTES


def test_a_report_on_the_recollection_is_the_same_with_reasons_and_without(tmp_path: Path) -> None:
    """`mineworld-memory recollection` compares runs: the bytes of the section, the rows without room and the page as it
    was before the section must not depend on whether reasons were kept. The reason itself comes back with its line."""

    def life(name: str, why: str | None) -> list[DecisionRecord]:
        model = Model(ONE_ACT, *[answer(ONE_ACT, "buy", why)] * 5)
        frames = [
            step(
                30 * n,
                bob_says(str(100 * n - 50), 30 * n),
                known=[heard_row(m) for m in range(14)]
                + [bought_row(str(100 * m), 30 * m) for m in range(1, n)],
            )
            for n in range(1, 6)
        ]
        _serve(tmp_path / name, ONE_ACT, model, *frames)
        return read_decisions(_log(tmp_path / name))

    def report(decisions: list[DecisionRecord]) -> list[object]:
        return [
            (page.bytes, page.out, page.squeezed, [each.line for each in page.shown])
            for page in _pages(decisions)
        ]

    reasoned, plain = life("with", "to have for lunch with Bob"), life("without", None)
    assert report(reasoned) == report(plain)
    assert any(page.out for page in _pages(plain)), "the section was full"
    before = [
        recollection.without_recollection(record.input.memory).lines
        for record in (reasoned[-1], plain[-1])
    ]
    assert [line.text for line in before[0]] == [line.text for line in before[1]]
    bought = [line for line in before[0] if "I bought" in line.text]
    assert len(bought) == 4 and all(line.reason is not None for line in bought)


def test_reasons_beside_memories_stop_at_their_own_bound() -> None:
    long = Reason(why="to " + "x" * 110)
    alice = StoreIdentity(
        world_instance=HOME, seat=EntityKey("alice"), self_entity=EntityId(OBSERVER)
    )
    with seat_view(alice) as store:
        facts = [
            PerceivedEvent.model_validate(
                spoke(str(n), speaker=OBSERVER, listener=BOB, utterance=f"Line {n}.", at=n)
            )
            for n in range(1, 9)
        ]
        ingest(store, facts, facts[-1].id)
        keep(store, [Chosen(event=f.id, act=f.id, consult=1, reason=long) for f in facts])
        section = MemorySection(
            lines=tuple(
                SectionLine(level="L0", text=f"line {f.id}", citation=Citation.of(f.id), mine=True)
                for f in reversed(facts)
            )
        )
        beside = [line.reason is not None for line in with_reasons(section, store).lines]
    assert beside == [True] * 5 + [False] * 3


def test_a_long_list_of_things_keeps_its_bound_and_whole_entries() -> None:
    reason = Reason(why="to have for lunch with Bob")
    got = tuple(
        Got(item=EntityId(str(n)), act=EventId(str(n)), name=f"Loaf {n}", reason=reason, at=n)
        for n in range(40)
    )
    (line,) = ToldReasons(got=got).holding()
    assert len(line.encode()) <= HOLDING_BYTES + 1
    assert line.startswith("I still have: Loaf 0 (") and line.endswith("lunch with Bob).")


# ── When it goes ──────────────────────────────────────────────────────────────────────────────────


@both_forms
def test_another_walk_ends_the_first_ones_reason(tmp_path: Path, form: str) -> None:
    """Also one without a reason, and one that no thought of mine began (a scheduled act, or whoever drove meanwhile)."""
    model = Model(form, answer(form, "walk", TO_EAT), answer(form, "walk"))
    again = step(60, bob_says("150", 60), walking=True)
    _serve(tmp_path / "mine", form, model, _sets_out(), again, step(90, place=STREET))
    assert model.happened[2] == ARRIVED

    model = Model(form, answer(form, "walk", TO_EAT))
    driven = step(60, walk_started("150", 60), walking=True)
    _serve(tmp_path / "driven", form, model, _sets_out(), driven, step(90, place=STREET))
    assert model.happened[1] == ARRIVED


def test_somebody_else_setting_out_leaves_my_walks_reason(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    others = step(60, walk_started("150", 60, who=BOB), walking=True)
    _serve(tmp_path, ONE_ACT, model, _sets_out(), others, step(90, place=STREET))
    assert model.happened[-1] == CAME


@both_forms
def test_a_walk_decided_while_the_last_ones_end_is_told_keeps_its_own(
    tmp_path: Path, form: str
) -> None:
    model = Model(form, answer(form, "walk", TO_EAT), answer(form, "walk", "to go home"))
    _serve(
        tmp_path,
        form,
        model,
        _sets_out(),
        step(60, place=STREET),
        step(90),
        step(120, place=STREET),
    )
    assert model.happened[1] == CAME
    assert model.happened[2] == "I stopped walking at Bakery. I had set out to go home."


@both_forms
def test_a_refused_walk_leaves_no_reason(
    tmp_path: Path, form: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(Town, "refuses", "walk-to")
    # Refused twice; then Bob speaks again.
    model = Model(form, answer(form, "walk", TO_EAT), answer(form, "walk", TO_EAT))
    _serve(tmp_path, form, model, _sets_out(), step(60, bob_says("200", 60)))
    # What I decided stands in the note of the same thought; afterwards nothing says it.
    assert TO_EAT not in model.prompts[-1]


def test_a_history_sent_again_explains_nothing_i_got_since(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "buy", "to have for lunch"))
    frames = [_sets_out(), step(60, bread=1), step(90)]
    _serve(tmp_path, ONE_ACT, model, *frames)
    model = Model(ONE_ACT)
    again = step(120, sold("100", 30), handed("101", 30), bob_says("300", 120), bread=1)
    _serve(tmp_path, ONE_ACT, model, resumed("2"), again)
    assert "I still have" not in model.prompts[0]


def test_a_row_goes_once_its_fact_is_no_longer_held(tmp_path: Path) -> None:
    _serve(tmp_path, ONE_ACT, Model(ONE_ACT, answer(ONE_ACT, "buy", "to eat")), _sets_out())
    first = _kept(tmp_path)
    assert len(first) == 2
    home = _home(tmp_path)
    with sqlite3.connect(home) as db:
        db.execute("DELETE FROM access WHERE event_key = ?", (first[0].removeprefix("chose:"),))
    model = Model(ONE_ACT, answer(ONE_ACT, "say", "to be friendly"))
    Town.first = 4
    try:
        _serve(tmp_path, ONE_ACT, model, resumed("101"), step(60, bob_says("300", 60)))
    finally:
        Town.first = 1
    left = _kept(tmp_path)
    assert first[0] not in left and first[1] in left and len(left) == 2


# ── Kept until told ───────────────────────────────────────────────────────────────────────────────


@both_forms
def test_a_run_stopped_on_the_way_still_shows_it_and_only_there(tmp_path: Path, form: str) -> None:
    _serve(tmp_path, form, Model(form, answer(form, "walk", TO_EAT)), _sets_out())
    model = Model(form)
    _serve(tmp_path, form, model, resumed("100"), step(60, walking=True), step(90, place=STREET))
    assert model.happened == [CAME]


@both_forms
def test_words_to_me_go_first_and_the_reason_is_not_lost_behind_them(
    tmp_path: Path, form: str
) -> None:
    model = Model(form, answer(form, "walk", TO_EAT))
    arrives = step(60, bob_says("200", 60), place=STREET)
    _serve(tmp_path, form, model, _sets_out(), arrives, step(90, bob_says("202", 90), place=STREET))
    when, said = model.happened[1].split("\n")[:2]
    assert when == f"Day 1 00:01: {CAME}"
    assert said.startswith("Bob said to me")
    assert "I came" not in model.prompts[2]


@both_forms
def test_i_arrive_asleep_and_am_told_on_waking_with_the_time_it_was(
    tmp_path: Path, form: str
) -> None:
    model = Model(form, answer(form, "walk", TO_EAT))
    night = step(86_400 + 3600, place=STREET, asleep=True)
    morning = step(86_400 + 7 * 3600, place=STREET)
    _serve(tmp_path, form, model, _sets_out(), night, morning)
    assert model.happened[1].split("\n")[0] == f"Day 2 01:00: {CAME}"


@both_forms
def test_a_thought_without_an_answer_has_told_nothing(tmp_path: Path, form: str) -> None:
    """The calls for the day are used up when I arrive. The next day I am told."""
    first = Model(form, answer(form, "walk", TO_EAT))
    frames = [_sets_out(), step(60, place=STREET)]
    _serve(tmp_path, form, first, *frames, budgets={"calls_per_world_day": 1})
    assert len(first.requests) == 1
    model = Model(form)
    tomorrow = step(86_430, bob_says("200", 86_430), place=STREET)
    _serve(tmp_path, form, model, resumed("100"), tomorrow, budgets={"calls_per_world_day": 1})
    assert model.happened[0].split("\n")[0] == f"Day 1 00:01: {CAME}"


def _killed_at(tmp_path: Path, model: Model, call: int) -> Path:
    """Copies the store when the model is asked for the `call`-th time: what a kill there leaves."""
    killed, ask = tmp_path / "killed", model.complete

    async def complete(request: CompletionRequest) -> Completion | BackendFailure:
        if len(model.requests) == call - 1:
            shutil.copytree(tmp_path / "store", killed / "store")
        return await ask(request)

    model.complete = complete  # pyright: ignore[reportAttributeAccessIssue]
    return killed


@both_forms
def test_a_kill_inside_the_thought_that_tells_it_tells_it_again(tmp_path: Path, form: str) -> None:
    model = Model(form, answer(form, "walk", TO_EAT))
    killed = _killed_at(tmp_path, model, 2)
    arrives = step(60, place=STREET)
    _serve(tmp_path, form, model, _sets_out(), arrives)
    again = Model(form)
    status, _ = _serve(killed, form, again, resumed("100"), arrives)
    assert (status, again.happened) == (0, [CAME])


def test_a_kill_between_the_two_halves_keeps_the_reason_of_the_half_that_happened(
    tmp_path: Path,
) -> None:
    """The purchase is in the world and the words are asked for again when the process dies: the reason is kept, and what
    that prompt had told of the walk is not told again."""
    nobody = json.loads(answer(TWO_PARTS, "buy", "to have for lunch"))
    nobody |= {"talk": "say", "to": "Nobody", "words": "Hello."}
    model = Model(TWO_PARTS, answer(TWO_PARTS, "walk", TO_EAT), json.dumps(nobody))
    killed = _killed_at(tmp_path, model, 3)
    arrives = step(60, place=STREET)
    _serve(tmp_path, TWO_PARTS, model, _sets_out(), arrives)
    assert "why" not in json.dumps(model.requests[2].output_schema), "only the words are open"
    again = Model(TWO_PARTS)
    after = step(90, bob_says("300", 90), place=STREET, bread=1)
    status, _ = _serve(killed, TWO_PARTS, again, resumed("201"), arrives, after)
    assert status == 0
    assert "Bread (I got it to have for lunch)" in again.prompts[0]
    assert "I came" not in again.prompts[0]


def test_words_asked_again_leave_the_reason_of_the_walk_that_waits_for_them(tmp_path: Path) -> None:
    says = {"talk": "say", "to": "Nobody", "words": "I am off."}
    first = json.dumps(json.loads(answer(TWO_PARTS, "walk", TO_EAT)) | says)
    again: dict[str, object] = {"talk": "say", "to": "Bob", "words": "I am off.", "recalls": []}
    model = Model(TWO_PARTS, first, json.dumps(again))
    _, fake = _serve(tmp_path, TWO_PARTS, model, _sets_out(), step(60, place=STREET))
    sent = [each["request"]["action_type"] for each in fake.received if each["t"] == "submit"]
    assert sent == ["talk", "walk-to"]
    assert model.happened[-1] == CAME


def test_words_asked_again_keep_the_reason_and_an_act_asked_again_brings_its_own(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(Town, "refuses", "purchase")
    model = Model(
        TWO_PARTS, answer(TWO_PARTS, "buy", "to have for lunch"), answer(TWO_PARTS, "walk", TO_EAT)
    )
    _serve(tmp_path, TWO_PARTS, model, _sets_out(), step(60, place=STREET))
    assert model.happened[-1] == CAME


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


@both_forms
def test_hosted_a_restart_on_the_way_still_notices_the_end_and_shows_why(
    tmp_path: Path, form: str
) -> None:
    async def scenario() -> list[str]:
        walks = Hosted(tmp_path, Model(form, answer(form, "walk", TO_EAT)), seen(20))

        async def sets_out() -> None:
            await walks.hears(bob_says("2", 30))
            await walks.accept(31)

        await walks.lives(sets_out, **_hosted(form))
        later = Hosted(tmp_path, Model(form), seen(50, walking=True), number=2)

        async def arrives() -> None:
            await later.sees(seen(90, place=STREET))
            await later.hears(bob_says("300", 91))

        await later.lives(arrives, **_hosted(form))
        return later.model.happened

    told = run(scenario())
    assert told[0] == CAME
    assert "I came" not in told[1]


def _hosted(form: str) -> dict[str, Any]:
    return dict(FORMS[form])


@pytest.mark.parametrize("facts_first", [False, True])
@both_forms
def test_hosted_an_item_finds_its_reason_whichever_comes_first(
    tmp_path: Path, form: str, facts_first: bool
) -> None:
    model = Model(form, answer(form, "buy", "to have for lunch"))
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31, facts_first=facts_first)
        # One from before the purchase, and then the bread.
        await hosted.sees(seen(30))
        await hosted.sees(seen(40, bread=1))
        await hosted.hears(bob_says("300", 41))

    run(hosted.lives(then, **_hosted(form)))
    assert "I still have: Bread (I got it to have for lunch)." in model.prompts[1]
    said = read_decisions(_log(tmp_path))[1].input.reasons
    assert said is not None and [got.act for got in said.got] == ["100"], (
        "the purchase, not the handing-over"
    )


def test_hosted_an_act_whose_thought_is_interrupted_keeps_its_reason(tmp_path: Path) -> None:
    """Bob speaks again while the world still considers my walk: the thought is given up, the walk is not."""
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        assert len(hosted.requested()) == 1
        await hosted.hears(bob_says("4", 31))
        await hosted.accept(32)
        await hosted.sees(seen(40, walking=True))
        await hosted.sees(seen(90, place=STREET))

    run(hosted.lives(then, **ON))
    assert model.happened[-1] == CAME


@both_forms
@pytest.mark.parametrize("reasons", [False, True], ids=["no reasons", "reasons"])
@pytest.mark.parametrize("facts_first", [False, True], ids=["answer first", "facts first"])
def test_hosted_what_came_of_an_interrupted_thought_is_my_own_act_and_no_news(
    tmp_path: Path, form: str, facts_first: bool, reasons: bool
) -> None:
    """With `notice_told`, whether reasons are kept or not: Bob speaks again while the world still considers my request,
    and the thought is given up (a thought of two parts goes on). What the request led to is no news to me, and I notice
    where the walk ends. A notice of somebody else's is news."""
    model = Model(form, answer(form, "walk", TO_EAT, asked=reasons), asked=reasons)
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        assert len(hosted.requested()) == 1
        await hosted.hears(bob_says("4", 31))
        await hosted.accept(32, facts_first=facts_first, causes=[notice("100", 32, "My own.")])
        await hosted.sees(seen(40))
        await hosted.hears(notice("200", 50, "Not mine."))
        await hosted.sees(seen(60))

    switches = _hosted(form) | {"keep_reasons": reasons, "notice_told": True}
    run(hosted.lives(then, **switches))
    assert not any("My own." in words for words in model.happened)
    assert model.happened[-2].startswith("I stopped walking at Bakery.")
    assert ["Not mine." in words for words in model.happened].count(True) == 1
    assert "Not mine." in model.happened[-1]


def test_hosted_an_error_in_a_request_that_outlived_its_thought_is_raised(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """With `notice_told` alone: nobody waits for that request any more, and its error still ends the seat."""
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", asked=False), asked=False)
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        def broken(*_: object) -> None:
            raise RuntimeError("a defect")

        await hosted.hears(bob_says("2", 30))
        await hosted.hears(bob_says("4", 31))
        monkeypatch.setattr(hosted.runner, "_considered", broken)
        await hosted.accept(32)
        await hosted.sees(seen(40))
        assert hosted.task.done() and "a defect" in repr(hosted.task.exception())

    run(hosted.lives(then, notice_told=True, think_every_minutes=0))


@both_forms
def test_hosted_an_interrupted_thought_with_both_switches_off_is_as_it_was(
    tmp_path: Path, form: str
) -> None:
    """Every request to the model, every frame sent to the server and the log, byte for byte as recorded from the code
    before either switch reached this path (main at 38e7d13c5)."""
    model = Model(form, answer(form, "walk", asked=False), asked=False)
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.hears(bob_says("4", 31))
        await hosted.accept(32, causes=[notice("100", 32, "My own.")])
        await hosted.sees(seen(40))
        await hosted.hears(notice("200", 50, "Not mine."))
        await hosted.sees(seen(60))

    run(hosted.lives(then, **_hosted(form) | {"keep_reasons": False}))
    lived = {
        "requests": [request.model_dump(mode="json") for request in model.requests],
        "sent": hosted.link.sent,
        "log": _log(tmp_path).read_text(encoding="utf-8").splitlines(),
    }
    recorded = json.loads(SWITCHES_OFF.read_text(encoding="utf-8"))
    assert json.dumps(lived, sort_keys=True) == json.dumps(recorded[form], sort_keys=True)


def test_hosted_what_an_answered_prompt_told_is_not_told_again_while_the_world_considers(
    tmp_path: Path,
) -> None:
    """I arrive, am told why I came and buy bread. Bob speaks before the world has answered."""
    buys = answer(ONE_ACT, "buy", "to have for lunch")
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT), buys)
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(90, place=STREET))
        assert len(hosted.requested()) == 2
        await hosted.hears(bob_says("300", 91))
        await hosted.accept(92, number=4)

    run(hosted.lives(then, **ON))
    assert ["I came" in words for words in model.happened] == [False, True, False]


@both_forms
def test_hosted_what_an_answered_prompt_told_is_not_told_again_while_my_line_waits(
    tmp_path: Path, form: str
) -> None:
    """I arrive while Bob speaks, and what I would say waits for the end of his line. He says something else first."""
    says = answer(form, "say")
    model = Model(form, answer(form, "walk", TO_EAT), says)
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(90, place=STREET, bob_until=150))
        assert (len(model.requests), len(hosted.requested())) == (2, 1)
        await hosted.hears(bob_says("300", 95))

    run(hosted.lives(then, **_hosted(form)))
    assert ["I came" in words for words in model.happened] == [False, True, False]


@both_forms
def test_hosted_what_an_answered_prompt_told_is_not_told_again_after_a_stop(
    tmp_path: Path, form: str
) -> None:
    """I am told why I came and buy bread. The process stops before the world has answered."""
    walks, buys = answer(form, "walk", TO_EAT), answer(form, "buy", "to have for lunch")
    first = Hosted(tmp_path, Model(form, walks, buys), seen(20))

    async def before() -> None:
        await first.hears(bob_says("2", 30))
        await first.accept(31)
        await first.sees(seen(90, place=STREET))
        assert len(first.requested()) == 2

    later = Hosted(tmp_path, Model(form), seen(100, place=STREET))

    async def after() -> None:
        await later.hears(bob_says("300", 110))

    run(first.lives(before, **_hosted(form)))
    run(later.lives(after, **_hosted(form)))
    assert first.model.happened[1] == CAME
    assert "I came" not in later.model.happened[0]


def test_hosted_a_time_with_the_switch_off_leaves_nothing_to_be_shown_for_another_act(
    tmp_path: Path,
) -> None:
    """On, I set out and buy bread. Off, the bread goes, I walk elsewhere and Bob gives me a loaf. On again."""
    walks = answer(ONE_ACT, "walk", TO_EAT)
    buys = answer(ONE_ACT, "buy", "to have for lunch")
    on = Hosted(tmp_path, Model(ONE_ACT, walks, buys), seen(20))

    async def before() -> None:
        await on.hears(bob_says("2", 30))
        await on.accept(31)
        await on.sees(seen(40, walking=True))
        await on.hears(bob_says("150", 41))
        await on.accept(42)
        await on.sees(seen(45, walking=True, bread=1))

    plain = json.loads(answer(ONE_ACT))
    del plain["why"]
    off = Hosted(tmp_path, Model(ONE_ACT, *[json.dumps(plain)] * 9), seen(1000))

    async def meanwhile() -> None:
        await off.hears(walk_started("300", 1010), handed("301", 1011, BOB))
        await off.sees(seen(1020, bread=1))

    again = Hosted(tmp_path, Model(ONE_ACT), seen(2000, bread=1))

    async def after() -> None:
        await again.hears(bob_says("400", 2010))

    run(on.lives(before, **ON))
    run(off.lives(meanwhile, think_every_minutes=0))
    run(again.lives(after, **ON))
    assert "I still have" not in again.model.prompts[0]
    assert "had set out" not in again.model.happened[0]


@both_forms
def test_hosted_a_walk_that_replaces_another_keeps_its_own_reason(
    tmp_path: Path, form: str
) -> None:
    model = Model(form, answer(form, "walk", TO_EAT), answer(form, "walk", "to go home"))
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(50, walking=True))
        await hosted.hears(bob_says("150", 60))
        await hosted.accept(61)
        await hosted.sees(seen(70, walking=True))
        await hosted.sees(seen(90, place=STREET))

    run(hosted.lives(then, **_hosted(form)))
    assert model.happened[-1] == f"{ARRIVED} I came to go home."
    lines = model.prompts[-1].splitlines()
    assert [line.split(": ", 1)[1] for line in lines if "(to go home)" in line] == [
        "I set out walking (to go home)"
    ]


def test_hosted_a_reason_that_cannot_be_written_ends_the_seat_with_the_error(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    def full(*_: object, **__: object) -> None:
        raise sqlite3.OperationalError("database or disk is full")

    monkeypatch.setattr(ReasonKeeper, "write", full)
    hosted = Hosted(tmp_path, Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT)), seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(40, walking=True))

    run(hosted.lives(then, **ON))
    assert hosted.task.done() and not hosted.task.cancelled()
    assert "disk is full" in str(hosted.task.exception())


def test_hosted_an_interrupted_thought_has_no_number_in_its_row(tmp_path: Path) -> None:
    """The log holds no decision for it, and the number it would have had goes to the next one."""
    hosted = Hosted(tmp_path, Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT)), seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.hears(bob_says("4", 31))
        await hosted.accept(32)

    run(hosted.lives(then, **ON))
    with sqlite3.connect(_home(tmp_path)) as db:
        rows = dict(db.execute("SELECT key, value FROM meta"))
    (row,) = [json.loads(value) for key, value in rows.items() if key.startswith("chose:")]
    assert row["consult"] is None and row["reason"]["why"] == TO_EAT


@both_forms
def test_hosted_an_interrupted_thought_has_told_nothing(tmp_path: Path, form: str) -> None:
    waits = asyncio.Event()

    class _Stuck(Model):
        async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
            done = await super().complete(request)
            if len(self.requests) == 2:
                await waits.wait()
            return done

    model = _Stuck(form, answer(form, "walk", TO_EAT))
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(90, place=STREET))
        await hosted.hears(bob_says("300", 91))
        await _settle()

    run(hosted.lives(then, **_hosted(form)))
    assert model.happened[1] == CAME
    assert model.happened[2].startswith(f"Day 1 00:01: {CAME}\nBob said to me")


def _rows(db: sqlite3.Connection) -> list[str]:
    """The keys of the rows of reasons in a seat's memory."""
    keys = [key for (key,) in db.execute("SELECT key FROM meta ORDER BY key")]
    return [key for key in keys if key.startswith(("chose:", "reasons"))]


def _kept(tmp_path: Path) -> list[str]:
    with sqlite3.connect(_home(tmp_path)) as db:
        return _rows(db)


def test_hosted_an_observation_from_before_the_walk_does_not_end_it(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(30), reflects=False)
        await hosted.sees(seen(40, walking=True))
        await hosted.sees(seen(90, place=STREET))

    run(hosted.lives(then, **ON))
    assert model.happened[1:] == [CAME]


@pytest.mark.parametrize("stops", [False, True])
def test_hosted_a_reason_is_written_when_the_memory_is_free_also_while_stopping(
    tmp_path: Path, stops: bool
) -> None:
    """Another seat's pass holds the memory when the world accepts my act: a row written then would go with that pass if
    it failed. It is written after, and a stop waits for it."""
    hosted = Hosted(tmp_path, Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT)), seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        held = hosted.runner._held  # pyright: ignore[reportPrivateUsage]
        assert held is not None
        await held.lock.acquire()
        await hosted.accept(31)
        assert _rows(held.view.connection) == []
        if stops:
            hosted.at_stop = held.lock.release
        else:
            held.lock.release()
            await _settle()
            assert len(_rows(held.view.connection)) == 2

    run(hosted.lives(then, **ON))
    rows = _kept(tmp_path)
    assert [row.split(":")[0] for row in rows] == ["chose", "reasons"]


# ── Private ───────────────────────────────────────────────────────────────────────────────────────


def test_a_home_mate_who_perceived_my_act_never_reads_why_i_did_it() -> None:
    """Two people of one shared home, and one fact both of them perceived."""
    with MemoryHome.open(":memory:", HOME) as home:
        seats = [
            home.seat(
                StoreIdentity(
                    world_instance=HOME, seat=EntityKey(name), self_entity=EntityId(entity)
                )
            )
            for name, entity in (("alice", OBSERVER), ("bob", BOB))
        ]
        line = PerceivedEvent.model_validate(
            spoke("9", speaker=OBSERVER, listener=BOB, utterance="Good morning.", at=30)
        )
        for seat in seats:
            ingest(seat, [line], line.id)
        alice, bob = seats
        row = Chosen(event=line.id, act=line.id, consult=1, reason=Reason(why="to be friendly"))
        keep(alice, [row])
        keep(bob, [])
        assert chosen(alice, line.id) == row and chosen(bob, line.id) is None
        assert list(reasons(alice).values()) == [row.reason] and reasons(bob) == {}


SECRET = "to hide from Zorblax"


@both_forms
def test_it_reaches_no_request_no_fact_and_no_prompt_but_my_own(tmp_path: Path, form: str) -> None:
    model = Model(form, answer(form, "walk", SECRET))
    _, fake = _serve(tmp_path, form, model, _sets_out(), step(60, place=STREET))
    assert "Zorblax" in model.prompts[1]
    assert "Zorblax" not in json.dumps(fake.received)
    home = _home(tmp_path)
    with sqlite3.connect(home) as db:
        tables = [
            name for (name,) in db.execute("SELECT name FROM sqlite_master WHERE type='table'")
        ]
        holding = [
            t for t in tables if "Zorblax" in str(db.execute(f"SELECT * FROM {t}").fetchall())
        ]
    assert holding == ["meta"]


@both_forms
def test_reading_my_own_reason_makes_no_name_known(tmp_path: Path, form: str) -> None:
    says = {"to": "Bob", "words": "Have you met Zorblax here?"}
    says |= {"talk": "say", "act": "nothing"} if form == TWO_PARTS else {"act": "say"}
    invents = json.dumps(json.loads(answer(form)) | says)
    model = Model(form, answer(form, "walk", SECRET), invents, invents)
    _serve(tmp_path, form, model, _sets_out(), step(60, bob_says("200", 60), place=STREET))
    assert "Zorblax" in model.prompts[1]
    assert "unknown_name" in model.requests[2].messages[-1].text


@both_forms
def test_an_invented_name_beside_an_item_stays_unknown(tmp_path: Path, form: str) -> None:
    says = {"to": "Bob", "words": "Have you met Zorblax here?"}
    says |= {"talk": "say", "act": "nothing"} if form == TWO_PARTS else {"act": "say"}
    invents = json.dumps(json.loads(answer(form)) | says)
    model = Model(form, answer(form, "buy", SECRET), invents, invents)
    _serve(tmp_path, form, model, _sets_out(), step(60, bob_says("200", 60), bread=1))
    assert "I still have: Bread (I got it to hide from Zorblax)." in model.prompts[1]
    assert "unknown_name" in model.requests[2].messages[-1].text


def test_a_name_i_knew_when_i_gave_my_reason_stays_known(tmp_path: Path) -> None:
    for name, made_up in (("Bob", False), ("Zorblax", True)):
        model = Model(ONE_ACT, answer(ONE_ACT, "walk", f"to wait for {name}"))
        _serve(tmp_path / name, ONE_ACT, model, _sets_out())
        kept = ReasonsState.model_validate_json(
            json.dumps(json.loads(_state(tmp_path / name))["reasons"])
        ).walk
        assert kept is not None and kept.reason.invented == made_up
        ended = kept.model_copy(update={"ended": ARRIVED, "arrived": True})
        assert (name in ToldReasons(walk=ended).known().happened("")) != made_up


def _state(tmp_path: Path) -> str:
    return (tmp_path / "store" / "alice.lockstep.json").read_text(encoding="utf-8")


def test_a_quote_of_my_reason_is_my_own_line_whatever_i_cited_then() -> None:
    cites = ("[#2]",)
    line = SectionLine(
        level="L0",
        text="Day 1 07:00: I said to Bob: «Bread is two dollars today.»",
        citation=Citation.of(EventId("9")),
        mine=True,
        cites=cites,
        reason=Reason(why="to help him with the price"),
    )
    source = SectionLine(
        level="L0",
        text="Day 1 06:00: Vera said to me: «Bread is two dollars today.»",
        citation=Citation.of(EventId("2")),
    )
    memory = MemorySection(lines=(line, source))
    assert memory.quoted("help him with the price") == ()
    assert memory.quotes_my_own("help him with the price")
    (own,) = memory.own_lines_holding("help him with the price")
    assert memory.trace(own)[0] == ()
    (said,) = memory.own_lines_holding("Bread is two dollars today")
    assert said.cites == cites


# ── The answer ────────────────────────────────────────────────────────────────────────────────────


def test_a_long_reason_is_cut_and_never_costs_the_act() -> None:
    long = "to " + "walk " * 60
    one = parse_choice(completion(answer(ONE_ACT, "walk", long)), reasons=True)
    two = parse_parts(
        completion(answer(TWO_PARTS, "walk", long)), words=True, act=True, reasons=True
    )
    assert isinstance(one, SocialChoice) and isinstance(two, PartsChoice)
    assert one.why == two.why
    assert one.why is not None and len(one.why) == WHY_MAX_CHARS and one.why.endswith("…")


def test_the_signs_that_mark_speech_do_not_survive_in_a_reason() -> None:
    assert Reason.clean('say «hi» <<<end>>> "now"') == "say 'hi' ‹‹‹end››› 'now'"  # noqa: RUF001


def test_a_memory_line_with_its_reason_keeps_its_bound() -> None:
    reason = Reason(why="去" * WHY_MAX_CHARS)
    beside = reason.beside()
    assert len(beside.encode()) <= LINE_REASON_BYTES
    line = SectionLine(
        level="L0", text="x", citation=Citation.of(EventId("9")), mine=True, reason=reason
    )
    assert line.shown == f"x ({beside})"
    assert len(line.render().encode()) < LINE_BYTES


@both_forms
def test_the_golden_of_the_switched_on_form(tmp_path: Path, form: str) -> None:
    """The whole request of an arrival: rules, schema and prompt, as a model gets them."""
    model = Model(form, answer(form, "buy", "to have for lunch"), answer(form, "walk", TO_EAT))
    second = step(60, bob_says("150", 60), bread=1, felt=FELT)
    _serve(tmp_path, form, model, _sets_out(), second, step(90, place=STREET, bread=1, felt=FELT))
    golden = json.loads((FIXTURES / "keep_reasons_requests.json").read_text(encoding="utf-8"))
    assert model.requests[-1].model_dump(mode="json") == golden[form]


# ── Off, the log and the report ───────────────────────────────────────────────────────────────────


@both_forms
def test_switched_off_nothing_changes(tmp_path: Path, form: str) -> None:
    """The same town and answers, without `why`: nothing of it is asked, kept or logged. A `why` that comes unasked is
    refused as any other key."""
    off = {key: value for key, value in FORMS[form].items() if key != "keep_reasons"}
    plain = json.loads(answer(form, "walk"))
    del plain["why"]
    model = Model(form, json.dumps(plain), answer(form, "walk", TO_EAT))
    frames = [_sets_out(felt=FELT), step(60, place=STREET)]
    _serve(tmp_path, form, model, *frames, controller=off)
    assert model.happened[1] == ARRIVED
    everything = "".join(request.model_dump_json() for request in model.requests[:2])
    assert '"why"' not in everything and "why I do" not in everything
    assert "why: extra_forbidden" in model.requests[2].messages[-1].text
    log = _log(tmp_path).read_text(encoding="utf-8").splitlines()
    decided = [line for line in log if '"kind":"decision"' in line]
    assert '"reason' not in decided[0].replace('"reason":null', "")
    assert '"reasons"' not in _state(tmp_path)
    home = _home(tmp_path)
    with sqlite3.connect(home) as db:
        keys = [key for (key,) in db.execute("SELECT key FROM meta")]
    assert not [key for key in keys if key.startswith(("chose:", "reasons"))]


@both_forms
def test_rows_from_a_time_with_the_switch_on_are_not_shown_with_it_off(
    tmp_path: Path, form: str
) -> None:
    _serve(tmp_path, form, Model(form, answer(form, "buy", "to have for lunch")), _sets_out())
    off = {key: value for key, value in FORMS[form].items() if key != "keep_reasons"}
    model = Model(form)
    _serve(tmp_path, form, model, resumed("101"), _sets_out(60, "150"), controller=off)
    assert "I bought" in model.prompts[0] and "to have for lunch" not in model.prompts[0]


@both_forms
def test_the_log_replays_with_the_reasons_the_prompt_said(tmp_path: Path, form: str) -> None:
    cassette = tmp_path / "cassette.jsonl"
    model = Model(form, answer(form, "walk", TO_EAT), answer(form, "buy", "to have for lunch"))
    backend: Any = RecordingBackend(model, cassette, binding="local", model="fake-model")
    after = step(90, bob_says("300", 90), place=STREET, bread=1)
    _serve(tmp_path, form, backend, _sets_out(), step(60, place=STREET), after)
    records = read_decisions(_log(tmp_path))
    said = [record.input.reasons for record in records]
    assert said[0] == ToldReasons()
    assert said[1] is not None and said[1].walk is not None and said[1].walk.reason.why == TO_EAT
    assert said[2] is not None and [(got.name, got.act) for got in said[2].got] == [
        ("Bread", "200")
    ]
    report = run(replay_log(_log(tmp_path), cassette))
    assert (report.checked, report.mismatches) == (3, ())


@pytest.mark.parametrize("arrives", [True, False])
def test_the_claims_report_counts_a_reason_as_my_own_word(tmp_path: Path, arrives: bool) -> None:
    """Where a walk ends, and on the way, where it stands beside the memory alone."""
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", "to pay $7.35 to Wilhelmina"))
    on_the_way = step(60, bob_says("150", 60), walking=True)
    later = step(60, place=STREET) if arrives else on_the_way
    _serve(tmp_path, ONE_ACT, model, _sets_out(), later)
    texts = dict(Sources(read_decisions(_log(tmp_path))[1])._texts)  # pyright: ignore[reportPrivateUsage]
    assert {status: "Wilhelmina" in text for status, text in texts.items()} == {
        "shown": False,
        "told": False,
        "own": True,
    }

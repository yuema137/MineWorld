"""The reason of an act of mine whose fact is about both sides: a gift, a pick-up, a put-down (#940; `ARC-402`).

Such a fact is no record of mine alone (`access.mine`), so what proves that my request caused it is the row the
Controller wrote when the world accepted it (`memory.provenance`).

```text
shown     beside the one line of the act, in both forms of the answer, for a lockstep and a hosted seat, after a restart
never     beside the same kind of fact by somebody else, on another person's page, beside a summary that begins with it,
          or beside a row about what somebody else did with it
own       my reason is my own word: a quote of it supports nothing, also where the line itself may be cited
```
"""

from __future__ import annotations

from pathlib import Path
from typing import Any

import pytest
import reasons_town
import test_lockstep_seat
from memory_fixtures import conversation_ended, rows, seat_view
from mineworld_sdk.wire.contract import PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EntityKey, EventId, WorldInstanceId
from reasons_town import (
    BOB,
    BREAD,
    FORMS,
    ONE_ACT,
    STREET,
    TWO_PARTS,
    Hosted,
    Model,
    Town,
    answer,
    bob_says,
    handed,
    resumed,
    seen,
    step,
    walk_started,
)
from scripted_seat import OBSERVER, PLACE, spoke
from support import run
from test_lockstep_seat import INSTANCE, hello, serve

from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.recollection import KEY
from mineworld_cognition.memory import MemoryHome, StoreIdentity, ingest
from mineworld_cognition.memory.provenance import Chosen, Reason, keep, reasons
from mineworld_cognition.memory.records import Citation
from mineworld_cognition.memory.retrieve import MemorySection, SectionLine, with_reasons

WHY = "to be a good neighbour"
ACTS = {
    "give": (OBSERVER, BOB, "I handed {0} to {1}.", "I handed Bread to Bob."),
    "put-down": (OBSERVER, PLACE, "I put {0} down at {1}.", "I put Bread down at Bakery."),
    "pick-up": (PLACE, OBSERVER, "I picked {0} up at {1}.", "I picked Bread up at Bakery."),
}
"""Each act: who hands over, who gets it, and its line in the words of its pack (`systems/inventory/src/wording.rs`)."""
ALICE = StoreIdentity(
    world_instance=WorldInstanceId(INSTANCE),
    seat=EntityKey("alice"),
    self_entity=EntityId(OBSERVER),
)
FROM_BOB = "Bob handed me Bread."
both_forms = pytest.mark.parametrize("form", [ONE_ACT, TWO_PARTS])
each_act = pytest.mark.parametrize("act", list(ACTS))


@pytest.fixture(autouse=True)
def town(monkeypatch: pytest.MonkeyPatch) -> None:
    before = reasons_town.caused

    def caused(kind: str, at: int, number: int, *, walking: bool = False) -> list[dict[str, Any]]:
        if kind in ACTS:
            return [_told(str(100 * number), at, kind)]
        return before(kind, at, number, walking=walking)

    monkeypatch.setattr(test_lockstep_seat, "FakeRun", Town)
    monkeypatch.setattr(reasons_town, "caused", caused)


def _worded(fact: dict[str, Any], text: str, other: str) -> dict[str, Any]:
    kind = "place" if other in (PLACE, STREET) else "person"
    refs = [{"kind": BREAD}, {"entity": {"id": other, "as": kind}}]
    return fact | {"wording": {"text": text, "refs": refs, "rule": None}}


def _moved(event: str, at: int, giver: str, taker: str) -> dict[str, Any]:
    """About both holders, as inventory states it (`systems/inventory/src/admit.rs`)."""
    return handed(event, at, giver=giver, to=taker) | {"subjects": [giver, taker]}


def _told(event: str, at: int, act: str) -> dict[str, Any]:
    giver, taker, text, _ = ACTS[act]
    other = taker if giver == OBSERVER else giver
    return _worded(_moved(event, at, giver, taker), text, other)


def _from_bob(event: str, at: int) -> dict[str, Any]:
    return _worded(_moved(event, at, BOB, OBSERVER), "{1} handed me {0}.", BOB)


def _offering(observation: dict[str, Any], act: str) -> dict[str, Any]:
    """The town of `reasons_town`, where `act` is on offer in place of the purchase."""
    offers = [
        offer | {"action_type": act, "wording": {"text": f"{act} one", "refs": []}}
        if offer["action_type"] == "purchase"
        else offer
        for offer in observation["affordances"]
    ]
    return observation | {"affordances": offers}


def _step(act: str, at: int, *facts: dict[str, Any], **what: Any) -> dict[str, Any]:  # noqa: ANN401
    frame = step(at, *facts, **what)
    return frame | {"observation": _offering(frame["observation"], act)}


def _lives(tmp_path: Path, form: str, model: Model, *frames: dict[str, Any], **more: Any) -> None:  # noqa: ANN401
    first = [] if frames[0]["t"] == "hello" else [hello()]
    controller = more.pop("controller", FORMS[form])
    serve(tmp_path, [*first, *frames, {"t": "bye"}], model, controller=controller, **more)


def _last(tmp_path: Path) -> MemorySection:
    return read_decisions(tmp_path / "store" / "alice.decisions.jsonl")[-1].input.memory


def _of(section: MemorySection, text: str) -> SectionLine:
    (line,) = (each for each in section.lines if text in each.text)
    return line


# ── Shown ─────────────────────────────────────────────────────────────────────────────────────────


@each_act
@both_forms
def test_the_reason_stands_beside_what_i_did(tmp_path: Path, form: str, act: str) -> None:
    """And not beside the bread Bob gave me before it and after it, which is the same kind of fact."""
    model = Model(form, answer(form, "buy", WHY))
    first = _step(act, 30, _from_bob("2", 29), bob_says("4", 30))
    _lives(tmp_path, form, model, first, _step(act, 60, _from_bob("150", 59), bob_says("152", 60)))
    prompt = model.prompts[1]
    assert f"{ACTS[act][3]} ({WHY})" in prompt and prompt.count(f"({WHY})") == 1
    line = _of(_last(tmp_path), ACTS[act][3])
    assert line.reason == Reason(why=WHY)
    assert not line.mine, "about both sides, as before"
    others = [each for each in _last(tmp_path).lines if FROM_BOB in each.text]
    assert [each.reason for each in others] == [None, None]


@each_act
@both_forms
def test_it_is_there_after_a_restart(tmp_path: Path, form: str, act: str) -> None:
    _lives(tmp_path, form, Model(form, answer(form, "buy", WHY)), _step(act, 30, bob_says("2", 30)))
    model = Model(form)
    _lives(tmp_path, form, model, resumed("100"), _step(act, 60, bob_says("150", 60)))
    assert f"{ACTS[act][3]} ({WHY})" in model.prompts[0]


@each_act
@pytest.mark.parametrize("facts_first", [False, True])
def test_hosted_it_is_there_and_after_a_restart(
    tmp_path: Path, act: str, facts_first: bool
) -> None:
    async def scenario() -> list[str]:
        model = Model(ONE_ACT, answer(ONE_ACT, "buy", WHY))
        one = Hosted(tmp_path, model, _offering(seen(20), act))

        async def acts() -> None:
            await one.hears(bob_says("2", 30))
            await one.accept(31, facts_first=facts_first)
            await one.sees(_offering(seen(40), act))
            await one.hears(bob_says("150", 41))

        await one.lives(acts, **FORMS[ONE_ACT])
        two = Hosted(tmp_path, Model(ONE_ACT), _offering(seen(50), act), number=2)

        async def hears() -> None:
            await two.hears(bob_says("300", 60))

        await two.lives(hears, **FORMS[ONE_ACT])
        return [model.prompts[-1], two.model.prompts[-1]]

    for prompt in run(scenario()):
        assert f"{ACTS[act][3]} ({WHY})" in prompt


@each_act
def test_switched_off_the_line_is_as_it_was(tmp_path: Path, act: str) -> None:
    prompts: list[str] = []
    for name, more in (("off", {"keep_reasons": False}), ("on", {})):
        # No reason was given, and none is kept.
        model = Model(ONE_ACT, answer(ONE_ACT, "buy", asked=name == "on"), asked=name == "on")
        (tmp_path / name).mkdir()
        frames = [_step(act, 30, bob_says("2", 30)), _step(act, 60, bob_says("150", 60))]
        _lives(tmp_path / name, ONE_ACT, model, *frames, controller=FORMS[ONE_ACT] | more)
        prompts.append(model.prompts[1])
    lines = [next(x for x in prompt.splitlines() if ACTS[act][3] in x) for prompt in prompts]
    assert lines[0] == lines[1] and lines[0].endswith(ACTS[act][3])


# ── Never beside anything else ────────────────────────────────────────────────────────────────────


def _line(level: str, text: str, *events: str, mine: bool = False) -> SectionLine:
    cite = Citation.of(*(EventId(event) for event in (events[0], events[-1])))
    return SectionLine(level=level, text=text, citation=cite, mine=mine)


def test_only_the_line_of_the_act_carries_it() -> None:
    """Lines of one page which all begin with my gift."""
    gift = PerceivedEvent.model_validate(_told("100", 30, "give"))
    row = Chosen(event=gift.id, act=gift.id, consult=1, reason=Reason(why=WHY))
    day = _line("L0", "I handed Bread to Bob.", "100")
    lines = (
        _line("L3", "Bob: I handed him Bread.", "100"),
        _line("L2", "Day 1: 2 notable moments.", "100", "140"),
        _line("L1", "Day 1 07:00: 1 notable moment.", "100"),
        day,
        _line("household", "Alice handed Bread to Bob.", "100"),
        _line(KEY, "Bob has Bread.", "100"),
    )
    with seat_view(ALICE) as store:
        ingest(store, [gift], gift.id)
        keep(store, [row])
        page = with_reasons(MemorySection(lines=lines), store)
    assert [line.level for line in page.lines if line.reason is not None] == ["L0"]
    assert [line.text for line in page.lines] == [line.text for line in lines]


def test_bob_who_got_it_never_reads_why() -> None:
    """Two people of one shared home, who both perceived the gift."""
    home_of = WorldInstanceId(INSTANCE)
    gift = PerceivedEvent.model_validate(_told("100", 30, "give"))
    with MemoryHome.open(":memory:", home_of) as home:
        alice, bob = (
            home.seat(
                StoreIdentity(
                    world_instance=home_of, seat=EntityKey(name), self_entity=EntityId(entity)
                )
            )
            for name, entity in (("alice", OBSERVER), ("bob", BOB))
        )
        for seat in (alice, bob):
            ingest(seat, [gift], gift.id)
        keep(alice, [Chosen(event=gift.id, act=gift.id, consult=1, reason=Reason(why=WHY))])
        page = MemorySection(lines=(_line("L0", "Alice handed me Bread.", "100"),))
        assert with_reasons(page, alice).lines[0].reason == Reason(why=WHY)
        assert with_reasons(page, bob) == page


def test_an_act_with_a_record_of_my_own_keeps_its_reason_there() -> None:
    """One act, one line: where a fact about both sides comes first, the reason stays with what I said."""
    gift = PerceivedEvent.model_validate(_told("100", 30, "give"))
    said = PerceivedEvent.model_validate(
        spoke("101", speaker=OBSERVER, listener=BOB, utterance="For you, Bob.", at=30)
    )
    with seat_view(ALICE) as store:
        ingest(store, [gift, said], said.id)
        why = Reason(why=WHY)
        keep(store, [Chosen(event=e.id, act=gift.id, consult=1, reason=why) for e in (gift, said)])
        assert [int(key) for key in reasons(store)] == [101]


@pytest.mark.parametrize("i_began", [True, False])
def test_beside_an_ended_talk_it_stands_right_behind_my_goodbye(i_began: bool) -> None:
    """It is why I took leave, not why we talked (#1005)."""
    pair = (EntityId(OBSERVER), EntityId(BOB)) if i_began else (EntityId(BOB), EntityId(OBSERVER))
    ended = conversation_ended(
        100, 330, *pair, EntityId(PLACE), 30, 330, 4, farewell_by=EntityId(OBSERVER)
    )
    with seat_view(ALICE) as store:
        ingest(store, [ended], ended.id)
        why = Reason(why="to get home before dark")
        keep(store, [Chosen(event=ended.id, act=ended.id, consult=1, reason=why)])
        gist = next(str(row["gist"]) for row in rows(store.dump(), "l0"))
        page = with_reasons(MemorySection(lines=(_line("L0", gist, "100"),)), store)
    (line,) = page.lines
    assert line.shown.endswith("; I said goodbye (to get home before dark)")


def test_a_reason_never_goes_to_a_fact_that_is_not_shown_nor_to_a_later_one() -> None:
    """My step moves Bob: my request caused his walk, which is kept and not shown. A gift of the same request carries the
    reason; without one nothing does, and not the bread Bob hands me afterwards."""
    his_walk, gift, from_bob = (
        PerceivedEvent.model_validate(fact)
        for fact in (
            walk_started("100", 30, who=BOB),
            _told("101", 30, "give"),
            _from_bob("102", 40),
        )
    )
    for mine, beside in (([his_walk, gift], [101]), ([his_walk], [])):
        with seat_view(ALICE) as store:
            ingest(store, [his_walk, gift, from_bob], from_bob.id)
            why = Reason(why=WHY)
            keep(store, [Chosen(event=e.id, act=his_walk.id, consult=1, reason=why) for e in mine])
            assert [int(key) for key in reasons(store)] == beside


# ── My own word ───────────────────────────────────────────────────────────────────────────────────


def test_a_quote_of_the_reason_supports_nothing_and_one_of_the_line_does() -> None:
    """The line may be cited, as before: it tells what Bob got. Why he got it is my own word."""
    line = _line("L0", "Day 1 07:00: I handed Bread to Bob.", "100")
    page = MemorySection(lines=(line.model_copy(update={"reason": Reason(why=WHY)}),))
    assert page.quoted("I handed Bread to Bob") and not page.quotes_my_own("I handed Bread to Bob")
    for quote in ("be a good neighbour", "to Bob to be a good neighbour"):
        assert page.quoted(quote) == ()
        (own,) = page.own_lines_holding(quote)
        assert page.trace(own)[0] == ()

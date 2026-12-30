"""One walk's end is told in one way on the page a person reads (#1073): the line that says the walk is over takes its
words from the fact, as the memory of the walk does. Without the fact it says what is seen, as before."""

from __future__ import annotations

import asyncio
from pathlib import Path
from typing import Any

import pytest
import test_lockstep_seat
from reasons_town import (
    ON,
    ONE_ACT,
    STREET,
    TO_EAT,
    Hosted,
    Model,
    Town,
    answer,
    bob_says,
    fact,
    person,
    resumed,
    seen,
    step,
)
from scripted_seat import OBSERVER
from support import run
from test_lockstep_seat import hello, serve

from mineworld_cognition.backend.model import (
    BackendFailure,
    Completion,
    CompletionRequest,
)

SEEN = "I stopped walking at Bakery."
WHY = " I had set out to get something to eat."
STUCK = "I got stuck on a walk"
ENDS = {
    "turned-away": "I was turned away at a full place on my way to High Street",
    "stalled": STUCK,
    "no-route": "I found no way on a walk",
}


@pytest.fixture(autouse=True)
def town(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(test_lockstep_seat, "FakeRun", Town)


def _ended(event: str, at: int, how: str) -> dict[str, Any]:
    place = {"entity": STREET, "entity_type": "place"}
    to = {"place": {"place": place, "local": None, "facing": None}}
    return fact(
        event,
        "walk-ended",
        {"person": person(OBSERVER), "destination": to, "outcome": how},
        at,
    )


def _serve(
    tmp_path: Path, model: Model, *frames: dict[str, Any], keep_reasons: bool = True
) -> None:
    controller = ON | {"keep_reasons": keep_reasons}
    status, _ = serve(tmp_path, [*frames, {"t": "bye"}], model, controller=controller)
    assert status == 0


def _setting_out() -> list[dict[str, Any]]:
    """I have seen High Street and know its name. At the bakery Bob greets me, and I set out for it."""
    return [step(10, place=STREET), step(30, bob_says("2", 30))]


@pytest.mark.parametrize("keep_reasons", [True, False])
@pytest.mark.parametrize("how", ENDS)
def test_the_page_says_how_my_walk_ended_in_the_words_of_my_memory(
    tmp_path: Path, how: str, keep_reasons: bool
) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT, asked=keep_reasons), asked=keep_reasons)
    end = step(60, _ended("200", 60, how))
    _serve(tmp_path, model, hello(), *_setting_out(), end, keep_reasons=keep_reasons)
    page = model.prompts[1]
    assert model.happened[1] == f"{ENDS[how]}. I am at Bakery." + (WHY if keep_reasons else "")
    assert page.count(ENDS[how]) == 2, page  # the memory of it, and what just happened
    assert "stopped walking" not in page, page


def test_without_the_fact_the_line_says_what_i_see(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    _serve(tmp_path, model, hello(), *_setting_out(), step(60))
    assert model.happened[1] == SEEN + WHY


def test_an_earlier_end_does_not_word_the_next_walks(tmp_path: Path) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT), answer(ONE_ACT, "walk", TO_EAT))
    frames = [step(60, _ended("150", 60, "stalled")), step(90, walking=True), step(120)]
    _serve(tmp_path, model, hello(), *_setting_out(), *frames)
    assert model.happened[1:] == [f"{STUCK}. I am at Bakery.{WHY}", SEEN + WHY]


def test_a_stop_between_the_fact_and_seeing_it_keeps_the_words(tmp_path: Path) -> None:
    first = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    told = step(60, _ended("200", 60, "stalled"), walking=True)
    _serve(tmp_path, first, hello(), *_setting_out(), told)
    model = Model(ONE_ACT)
    _serve(tmp_path, model, resumed("200"), step(90))
    assert model.happened == [f"{STUCK}. I am at Bakery.{WHY}"]


def test_hosted_a_fact_that_comes_after_i_saw_it_still_words_the_line_that_waits(
    tmp_path: Path,
) -> None:
    waits = asyncio.Event()

    class _Slow(Model):
        async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
            done = await super().complete(request)
            if len(self.requests) == 2:
                await waits.wait()
            return done

    model = _Slow(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    hosted = Hosted(tmp_path, model, seen(20))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(40, walking=True))
        await hosted.hears(bob_says("150", 41))
        await hosted.sees(seen(60))
        await hosted.hears(_ended("200", 59, "stalled"))
        waits.set()
        await hosted.sees(seen(61))

    run(hosted.lives(then, **ON))
    assert model.happened[2] == f"{STUCK}. I am at Bakery.{WHY}"
    assert "stopped walking" not in model.prompts[2]


def test_hosted_the_next_walk_to_the_same_place_is_not_told_with_the_last_ones_end(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The facts of the second walk come only after I have seen that it is over."""
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT), answer(ONE_ACT, "walk", TO_EAT))
    hosted = Hosted(tmp_path, model, seen(20))

    async def not_yet(*_facts: dict[str, Any]) -> None:
        return None

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        await hosted.accept(31)
        await hosted.sees(seen(40, walking=True))
        await hosted.hears(_ended("150", 59, "stalled"))
        await hosted.sees(seen(60))
        with monkeypatch.context() as late:
            late.setattr(hosted, "hears", not_yet)
            await hosted.accept(61)
        await hosted.sees(seen(70, walking=True))
        await hosted.sees(seen(90, place=STREET))

    run(hosted.lives(then, **ON))
    assert model.happened[1:] == [
        f"{STUCK}. I am at Bakery.{WHY}",
        "I have arrived at High Street. I came to get something to eat.",
    ]


def test_hosted_an_end_heard_before_the_walks_own_answer_is_that_walks(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    model = Model(ONE_ACT, answer(ONE_ACT, "walk", TO_EAT))
    hosted = Hosted(tmp_path, model, seen(20))
    hears = hosted.hears

    async def and_its_end(*facts: dict[str, Any]) -> None:
        await hears(*facts, _ended("150", 59, "stalled"))

    async def then() -> None:
        await hosted.hears(bob_says("2", 30))
        with monkeypatch.context() as early:
            early.setattr(hosted, "hears", and_its_end)
            await hosted.accept(31, facts_first=True)
        await hosted.sees(seen(40, walking=True))
        await hosted.sees(seen(60))

    run(hosted.lives(then, **ON))
    assert model.happened[1] == f"{STUCK}. I am at Bakery.{WHY}"

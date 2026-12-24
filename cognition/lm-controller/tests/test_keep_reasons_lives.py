"""Random lives with `[controller] keep_reasons`, in both seats and both forms of the answer, against the real seats.

Each act carries a number of its own, in its reason or in the feeling it was done with. Whatever happens (a stop, a kill
while the model is asked, a refusal, a model that is down, newer words, another driver's walk, things eaten or given),
every prompt says exactly the reasons that are due: the one of the walk that has just ended, until a model has answered;
the one of the thing still held; and beside each memory only that act's own.
"""

from __future__ import annotations

import asyncio
import json
import random
import re
import shutil
from dataclasses import dataclass
from pathlib import Path
from typing import Any, cast

import pytest
import test_lockstep_seat
from reasons_town import (
    BOB,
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
    walk_started,
)
from scripted_seat import PLACE
from support import completion, run
from test_lockstep_seat import hello, serve

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest

LIVES, MINUTES = 50, 14
"""Four times fifty lives, of so many steps each."""
KINDS = {"walk-to": "walk", "purchase": "buy", "talk": "say"}
WORDED = {"walk": "I set out walking", "buy": "I bought", "say": "I said to Bob"}
BESIDE = re.compile(r"^Day (\d+) (\d\d):(\d\d): (.*) \((?:[^()]*?)n(\d+)[^()]*\)$")
ENDED = re.compile(r"I (?:came|had set out|felt)[^.\n]*?\bn(\d+)")
HELD = re.compile(r"^I still have: Bread \(.*?n(\d+).*\)\.$")


@dataclass
class Act:
    number: int
    kind: str
    at: int
    shows: bool
    """Whether it has a reason, or a feeling where the person gave none."""


class Life:
    """The world of one person, and what their prompts must say."""

    def __init__(self, seed: int, form: str) -> None:
        self.rng, self.form = random.Random(seed), form
        self.at, self.place, self.walks_to = 30, PLACE, ""
        self.bread, self.last_id, self.count = 0, 1, 0
        self.acts: dict[int, list[Act]] = {}
        """By number. A feeling's number is its moment, which several acts can share."""
        self.walk: Act | None = None
        self.over: Act | None = None
        """The walk whose end no model has been told."""
        self.held: Act | None = None
        self.next: dict[str, tuple[int, bool]] = {}
        """Of the newest answer, per kind of act: its number, and whether it has a reason."""
        self.asked = 0

    @property
    def other(self) -> str:
        return STREET if self.place == PLACE else PLACE

    def sees(self) -> dict[str, Any]:
        return seen(
            self.at,
            place=self.place,
            walking=bool(self.walks_to),
            bread=self.bread,
            felt=self.felt,
            to=self.other,
        )

    @property
    def felt(self) -> dict[str, int]:
        return {f"n{self.at}": 1}

    def passes(self) -> list[dict[str, Any]]:
        """A minute or a night goes by; at most one thing happens, and perhaps Bob speaks."""
        self.at += self.rng.choice([60, 60, 60, 30_000])
        facts: list[dict[str, Any]] = []
        what = self.rng.choice(["ends", "ends", "stops", "driven", "eaten", "given", "", ""])
        if what in ("ends", "stops") and self.walks_to:
            self.place = self.walks_to if what == "ends" else self.place
            self.walks_to = ""
            self.over = self.walk if self.walk is not None and self.walk.shows else self.over
            self.walk = None
        elif what == "driven":
            facts.append(walk_started(self.id(), self.at))
            self.walk, self.over, self.walks_to = None, None, self.other
        elif what == "eaten":
            self.bread, self.held = 0, None
        elif what == "given":
            self.bread += 1
            facts.append(handed(self.id(), self.at, BOB))
        if self.rng.random() < 0.6:
            facts.append(bob_says(self.id(), self.at))
        return facts

    def id(self) -> str:
        self.last_id += 1
        return str(self.last_id)

    def number(self) -> int:
        """Of the next accepted request: its facts are `100 * number` and the one after."""
        number = self.last_id // 100 + 1
        self.last_id = 100 * number + 1
        return number

    def accepted(self, kind: str, plan: dict[str, tuple[int, bool]]) -> None:
        number, reasoned = plan[kind]
        act = Act(number, kind, self.at, reasoned or kind != "say")
        self.acts.setdefault(number, []).append(act)
        if kind == "walk":
            self.walk, self.over, self.walks_to = act, None, self.other
        elif kind == "buy":
            self.bread += 1
            self.held = act

    def answers(self, request: CompletionRequest) -> str:
        """What the person decides. Without a reason the feeling of the moment carries the number."""
        self.count += 1
        asked = cast("dict[str, Any]", request.output_schema)["properties"]
        if "act" not in asked:
            # The words alone are asked for again: the act they came with keeps its reason.
            return json.dumps({"talk": "none", "to": None, "words": "", "recalls": []})
        act = self.rng.choice(["walk", "walk", "buy", "buy", "say", "nothing"])
        given = self.rng.choice(["to do n{}", "because of n{}", None])
        if act == "say" and self.form == TWO_PARTS:
            given = None  # `why` goes with an act, and these are only words
        number = 1_000_000 + self.count
        why = None if given is None else given.format(number)
        self.next = {act: (self.at if why is None else number, why is not None)}
        body = json.loads(answer(self.form, act, why))
        if "talk" in asked and act in ("walk", "buy") and self.rng.random() < 0.4:
            body |= {"talk": "say", "to": "Bob", "words": f"Hello {self.count}."}
            self.next["say"] = (0, False)
        return json.dumps({key: value for key, value in body.items() if key in asked})

    def reads(self, prompt: str) -> None:
        self.asked += 1
        head, tail = prompt.rsplit("WHAT JUST HAPPENED\n", 1)
        ends = [int(n) for n in ENDED.findall(tail)]
        assert ends == ([self.over.number] if self.over else []), prompt
        lines = head.splitlines()
        held = [int(found[1]) for line in lines if (found := HELD.match(line))]
        assert held == ([self.held.number] if self.held else []), prompt
        for line in lines:
            if (found := BESIDE.match(line)) is None:
                continue
            when = (int(found[1]) - 1) * 86_400 + int(found[2]) * 3600 + int(found[3]) * 60
            assert any(
                act.shows and found[4].startswith(WORDED[act.kind]) and when == act.at // 60 * 60
                for act in self.acts[int(found[5])]
            ), line


# ── Lockstep ──────────────────────────────────────────────────────────────────────────────────────


class _Dying(Model):
    """Answers as the life decides. One call in ten is the process's last: the store is copied as it is then."""

    def __init__(self, life: Life, home: Path) -> None:
        super().__init__(life.form)
        self.life, self.home, self.dead = life, home, False
        self.told: Act | None = None
        self.accepted = False

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.requests.append(request)
        if self.dead:
            return completion(answer(self.life.form))
        first = len(request.messages) == 2
        if first:
            self.life.reads(request.messages[1].text)
            self.told, self.accepted = self.life.over, False
        if self.life.rng.random() < 0.1:
            self.dead = True
            shutil.copytree(self.home / "store", self.home / "next" / "store")
            if not self.accepted and self.life.over is None and self.life.walk is None:
                self.life.over = self.told
            return completion(answer(self.life.form))
        self.life.over = None
        return completion(self.life.answers(request))


class _LivingTown(Town):
    life: Life
    model: _Dying
    left = 0
    frame: str | None = None

    async def read(self) -> str | None:
        await asyncio.sleep(0)
        if self._to_send:
            return self._to_send.popleft()
        kind = type(self)
        if self.model.dead or (
            kind.frame is None and (kind.left <= 0 or self.life.rng.random() < 0.1)
        ):
            return json.dumps({"t": "bye"})
        if kind.frame is None:
            kind.left -= 1
            facts = self.life.passes()
            through = facts[-1]["id"] if facts else None
            body = {"t": "step", "seat": "alice", "at": self.life.at}
            body |= {"observation": self.life.sees(), "perceived": facts, "through": through}
            kind.frame = json.dumps(body)
        self._at = self.life.at
        # The host asks for the next frame once this one is done with, so a kill inside it leaves it to be sent again.
        return kind.frame

    def write(self, line: str) -> None:
        frame = json.loads(line)
        if frame["t"] == "submit":
            action = frame["request"]["action_type"]
            self.refuses = action if self.life.rng.random() < 0.15 else None
            if self.refuses is None:
                self._walking = bool(self.life.walks_to)
                self._number = self.life.number() - 1
                self.life.accepted(KINDS[action], self.life.next)
                self.model.accepted = True
        elif frame["t"] == "done" and not self.model.dead:
            type(self).frame = None
        super().write(line)


@pytest.mark.parametrize("form", [ONE_ACT, TWO_PARTS])
def test_lives_of_a_lockstep_seat(
    tmp_path: Path, form: str, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setattr(test_lockstep_seat, "FakeRun", _LivingTown)
    asked = shown = kills = 0
    for seed in range(LIVES):
        life, home = Life(seed, form), tmp_path / str(seed)
        home.mkdir()
        _LivingTown.life, _LivingTown.left, _LivingTown.frame = life, MINUTES, None
        first = True
        while _LivingTown.left > 0 or _LivingTown.frame is not None:
            model = _LivingTown.model = _Dying(life, home)
            opening = hello() if first else resumed(str(life.last_id))
            status, _ = serve(
                home,
                [opening],
                model,
                controller=FORMS[form],
                budgets={"calls_per_wall_hour": 1000},
            )
            assert status == 0
            if model.dead:
                home, kills = home / "next", kills + 1
            first = False
        asked, shown = asked + life.asked, shown + len(life.acts)
    assert (asked > 600, shown > 300, kills > 40) == (True, True, True), (asked, shown, kills)


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


class _Living(Model):
    """Answers, fails, or thinks until newer words come."""

    def __init__(self, life: Life) -> None:
        super().__init__(life.form)
        self.life, self.stuck = life, False
        self.calm = False

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.requests.append(request)
        if len(request.messages) == 2:
            self.life.reads(request.messages[1].text)
        chance = 1.0 if self.calm else self.life.rng.random()
        if chance < 0.1:
            return BackendFailure(reason="unauthorized")
        if chance < 0.3:
            self.stuck = True
            await asyncio.Event().wait()
        self.life.over = None
        return completion(self.life.answers(request))


async def _lives(life: Life, home: Path, minutes: int) -> int:
    """Returns how often newer words came while the world considered an act."""
    interrupted = 0

    async def then() -> None:
        nonlocal minutes, interrupted
        plans: list[dict[str, tuple[int, bool]]] = []
        answered = 0

        def planned() -> None:
            plans.extend(dict(life.next) for _ in hosted.requested()[len(plans) :])

        while minutes > 0:
            minutes -= 1
            facts = life.passes()
            if facts:
                await hosted.hears(*facts)
                planned()
            await hosted.sees(life.sees())
            planned()
            while len(plans) > answered:
                if life.rng.random() < 0.2:
                    interrupted += 1
                    await hosted.hears(bob_says(life.id(), life.at))
                    planned()
                kind = KINDS[hosted.requested()[answered]["request"]["action_type"]]
                life.accepted(kind, plans[answered])
                answered += 1
                first, number = life.rng.random() < 0.5, life.number()
                await hosted.accept(life.at, facts_first=first, number=number)
                planned()
            if life.rng.random() < 0.1:
                return

    while minutes > 0:
        hosted = Hosted(home, _Living(life), life.sees())
        await hosted.lives(then, **FORMS[life.form])
    return interrupted


@pytest.mark.parametrize("form", [ONE_ACT, TWO_PARTS])
def test_lives_of_a_hosted_seat(tmp_path: Path, form: str) -> None:
    asked = shown = interrupted = 0
    for seed in range(LIVES):
        life = Life(seed, form)
        interrupted += run(_lives(life, tmp_path / str(seed), MINUTES))
        asked, shown = asked + life.asked, shown + len(life.acts)
    assert (asked > 300, shown > 120, interrupted > 25) == (True, True, True), (
        asked,
        shown,
        interrupted,
    )

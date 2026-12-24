"""Random lives of `Received` and `Pending` together, each from its own fixed seed (`ARC-402` item 8).

In each life a person gets things, sleeps, is spoken to, thinks of something else, and their thoughts are answered, fail,
are interrupted or die with the process, in any order. Afterwards the model answers, and then:

- everything they got has been told, exactly once; if they also ate, nothing has been told that they never got;
- nothing is left waiting, and no thought is raised for a gain that has been told.
"""

from __future__ import annotations

import random
import re
from collections import Counter
from typing import Any, cast

import pytest
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EntityId, EventId
from scripted_seat import OBSERVER
from test_lockstep_seat import step
from test_notice_received import (
    BOB,
    BREAD,
    NAMES,
    SHOP,
    SOUP,
    _facts,  # pyright: ignore[reportPrivateUsage]
    _got,  # pyright: ignore[reportPrivateUsage]
    _handed,  # pyright: ignore[reportPrivateUsage]
    _seen,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.received import Received, ReceivedState
from mineworld_cognition.controller.triggers import Pending
from mineworld_cognition.memory.names import NameBook

LIVES = 100
TOLD = "I now have: "
HAPPENS = (
    *("gain", "gain", "look", "asleep", "take", "take", "answer", "fail", "fail"),
    *("interrupted", "restart", "other", "eat"),
)


class _Life:
    """What a seat does with `Received` and `Pending`, step by step, without a store, a model or a world."""

    def __init__(self, seed: int, *, hosted: bool, eats: bool) -> None:
        self.rng = random.Random(seed)
        self.hosted, self.eats = hosted, eats
        people = {EntityId(BOB): "Bob", EntityId(SHOP): "Mart"}
        self.names = NameBook(cast(Any, None), dict[Any, Any](people))
        self.received, self.pending = Received(), Pending()
        self.kept: ReceivedState = self.received.state
        """What the hosted seat's memory holds; a lockstep seat ends only between steps, with all it has."""
        self.at = self.events = self.thoughts = 0
        self.held, self.got, self.told = Counter[str](), Counter[str](), Counter[str]()
        self.running: Trigger | None = None
        self.look()

    def look(self, *, asleep: bool = False) -> None:
        held = {item: count for item, count in self.held.items() if count}
        seen = _seen(step(self.at), held, asleep=asleep)["observation"]
        notice = self.received.observed(Observation.model_validate(seen), self.names)
        self.kept = self.received.state
        if notice is not None:
            self.pending.add(
                _got(notice.words), self.at, 0.0, instead_of=notice.instead_of, joins=notice.joins
            )

    def take(self) -> None:
        if self.running is not None:
            return
        if self.hosted:
            self.received.give_back()
        waiting = self.pending.take_waiting()
        if waiting is not None:
            self.running = waiting.trigger
            self.thoughts += 1
            self.received.consulted(self.running)

    def ends(self, *, answered: bool) -> None:
        if self.running is None:
            return
        self.received.ended(answered=answered)
        self.kept = self.received.state
        if answered:
            self._count(self.running.words)
        self.running = None

    def _count(self, words: str) -> None:
        for line in words.split("\n"):
            _, said, items = line.partition(TOLD)
            for item in items.rstrip(".").split("; ") if said else ():
                count = re.search(r" \((\d+)", item)
                self.told[item.split(" ")[0]] += 1 if count is None else int(count[1])

    def other(self) -> None:
        words = f"Felt {self.at}."
        trigger = Trigger(event=EventId("2"), kind="feeling", speaker=None, words=words)
        self.pending.offer(trigger, self.at, 0.0)
        self.look()

    def happens(self, what: str) -> None:
        self.at += 60
        if not self.hosted:
            self.ends(answered=self.rng.random() < 0.5)  # a lockstep thought ends in its own step
        if what == "gain":
            item, giver = self.rng.choice((BREAD, SOUP)), self.rng.choice((BOB, SHOP))
            self.held[item] += 1
            self.got[NAMES[item]] += 1
            self.events += 1
            fact = _handed(str(self.events), item, giver, self.at)
            self.received.heard(_facts(fact), EntityId(OBSERVER))
            self.kept = self.received.state
            if self.rng.random() < 0.8:
                self.look()
        elif what == "eat" and self.eats:
            item = self.rng.choice((BREAD, SOUP))
            self.held[item] = max(0, self.held[item] - 1)
        elif what in ("look", "asleep"):
            self.look(asleep=what == "asleep")
        elif what == "take":
            self.take()
        elif what in ("answer", "fail"):
            self.ends(answered=what == "answer")
        elif what == "other":
            self.other()
        elif what == "interrupted" and self.hosted:
            event = EventId(str(1000 + self.at))
            line = Trigger(event=event, kind="spoken_to", speaker=EntityId(BOB), words="hi")
            self.pending.offer(line, self.at, 0.0)
            self.running = None
        elif what == "restart":
            state = self.kept if self.hosted else self.received.state
            self.received = Received(ReceivedState.model_validate_json(state.model_dump_json()))
            if self.hosted:
                self.running, self.pending = None, Pending()

    def the_model_answers_again(self) -> None:
        self.ends(answered=True)
        self.at += 60
        self.other()
        for _ in range(12):
            self.take()
            self.ends(answered=True)
            self.at += 60
            self.look()


@pytest.mark.parametrize("eats", [False, True])
@pytest.mark.parametrize("hosted", [False, True])
def test_whatever_happens_each_gain_is_told_once(hosted: bool, eats: bool) -> None:
    for seed in range(LIVES):
        life = _Life(seed, hosted=hosted, eats=eats)
        for _ in range(life.rng.randint(5, 60)):
            life.happens(life.rng.choice(HAPPENS))
        life.the_model_answers_again()

        if eats:
            assert life.told <= life.got, seed
        else:
            assert life.told == life.got, seed
        state = life.received.state
        assert not (state.waiting or state.telling or state.back or state.told), seed
        assert not state.handed, seed
        assert life.pending.held() == (), seed
        thoughts = life.thoughts
        for _ in range(3):
            life.at += 60
            life.look()
            life.take()
        assert life.thoughts == thoughts, seed

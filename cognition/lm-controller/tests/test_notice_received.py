"""Getting an item is a change I notice (`received`, `pr-da-words-and-act.md` D-DA-3, T-12; `ARC-402`).

A scripted run plays `mineworld run --cognition`'s side of the pipe, so what I hold at each step is a literal:

```text
once      a purchase, a gift and a pick-up each make one consult, with the giver where a fact names one
none      eating, unchanged holdings, the first observation, and the switch off
asleep    what came in the night is told once, on waking, in the one thought that waking prompts
waits     a person's line goes first; the gain is told after it, and not when it is gone by then
kept      a run or a hosted seat that starts again compares with what it last saw
giver     named only for all of the gain, and never from a history that is sent again
untold    a consult that is abandoned, killed or not answered has told nothing
```
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any, cast

import pytest
from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import EntityId, EventId
from scripted_seat import (
    OBSERVER,
    PLACE,
    FakeClock,
    Link,
    ScriptedServer,
    perceived,
    spoke,
    until,
)
from support import completion, run
from test_lockstep_seat import NOTHING, hello, serve, step
from test_speaking_hold import (
    _counters,  # pyright: ignore[reportPrivateUsage]
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _talk_to_bob,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import BackendFailure, Completion, CompletionRequest
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.received import Received
from mineworld_cognition.controller.triggers import Pending
from mineworld_cognition.memory.names import NameBook

ON: dict[str, object] = {"notice_received": True, "think_every_minutes": 0}
BREAD, SOUP = "19", "20"
SHOP, BOB = "30", "5"
"""The shop's keeper is an organization: nobody perceives its name, only that of the place, `PLACE`."""
NAMES = {BREAD: "Bread", SOUP: "Soup"}


class _Model:
    def __init__(self) -> None:
        self.told: list[str] = []
        """What each consult said had just happened."""

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        self.told.append(request.messages[1].text.rsplit("WHAT JUST HAPPENED\n", 1)[1])
        return completion(NOTHING)

    async def aclose(self) -> None:
        return None


def _record(entity: str, kind: str, payload: object) -> dict[str, Any]:
    return {"entity": entity, "component_type": kind, "schema_version": 1, "payload": payload}


def _entity(entity: str, kind: str, *components: dict[str, Any]) -> dict[str, Any]:
    here = {"entity": PLACE, "entity_type": "place"}
    return {
        "id": entity,
        "entity_type": kind,
        "location": {"place": here, "local": None, "facing": None},
        "tags": [],
        "components": list(components),
    }


def _item(item: str) -> dict[str, str]:
    return {"entity": item, "entity_type": "item"}


def _seen(
    frame: dict[str, Any], held: dict[str, int], *, asleep: bool = False, named: bool = True
) -> dict[str, Any]:
    """`frame` with what I hold, and the place's catalogue and the others' names where `named`."""
    mine = [
        _record(
            OBSERVER,
            "holdings",
            {"held": [{"item": _item(item), "count": count} for item, count in held.items()]},
        ),
        _record(OBSERVER, "display-name", {"name": "Alice"}),
    ]
    if asleep:
        mine.append(_record(OBSERVER, "asleep", {"asleep": True, "since": 0}))
    entities = [_entity(OBSERVER, "person", *mine)]
    if named:
        kinds = [{"item": _item(item), "name": name} for item, name in NAMES.items()]
        entities += [
            _entity(
                PLACE,
                "place",
                _record(PLACE, "item-catalogue", {"kinds": kinds}),
                _record(PLACE, "display-name", {"name": "Mart"}),
            ),
            _entity(BOB, "person", _record(BOB, "display-name", {"name": "Bob"})),
        ]
    frame["observation"]["entities"] = entities
    return frame


def _handed(
    event: str, item: str, giver: str, at: int, *, count: int = 1, to: str = OBSERVER
) -> dict[str, Any]:
    """`items-transferred`, as inventory states it: `giver` handed me, or `to`, so many of `item`."""
    payload = {"from": giver, "to": to, "item": _item(item), "count": count}
    body = {"event_type": "items-transferred", "schema_version": 1, "payload": payload}
    fact = spoke(event, speaker=giver, at=at)
    return fact | {"event_type": "items-transferred", "payload": body}


def _bought(
    event: int,
    item: str,
    at: int,
    *,
    count: int = 1,
    seller: str = SHOP,
    buyer: str = OBSERVER,
) -> list[dict[str, Any]]:
    """A purchase in the shop, mine or `buyer`'s, as economy and inventory state it."""
    handed = _handed(str(event + 1), item, seller, at, count=count, to=buyer)
    place = {"entity": PLACE, "entity_type": "place"}
    sale = {"buyer": buyer, "seller": seller, "item": _item(item), "count": count, "price": 267}
    body = {"event_type": "sold", "schema_version": 1, "payload": sale | {"place": place}}
    return [handed | {"id": str(event), "event_type": "sold", "payload": body}, handed]


def _comes_in(event: str, at: int) -> dict[str, Any]:
    """Bob comes into my place from the street."""
    payload = {
        "person": {"entity": BOB, "entity_type": "person"},
        "from": {"entity": "8", "entity_type": "place"},
        "place": {"entity": PLACE, "entity_type": "place"},
    }
    body = {"event_type": "person-entered-place", "schema_version": 1, "payload": payload}
    came = {"event_type": "person-entered-place", "payload": body}
    return spoke(event, speaker=BOB, at=at) | came


def _observed(at: int, held: dict[str, int], *, named: bool = True) -> Observation:
    return Observation.model_validate(_seen(step(at), held, named=named)["observation"])


def _facts(*facts: dict[str, Any]) -> list[PerceivedEvent]:
    return [PerceivedEvent.model_validate(fact) for fact in facts]


def _got(words: str) -> Trigger:
    return Trigger(event=EventId("2"), kind="received", speaker=None, words=words)


def _lockstep(
    tmp_path: Path, *steps: dict[str, Any], since: str | None = None, on: bool = True
) -> list[str]:
    model = _Model()
    first = hello() | {"since": {"alice": since}}
    off: dict[str, object] = {"think_every_minutes": 0}
    tmp_path.mkdir(exist_ok=True)
    status, _ = serve(tmp_path, [first, *steps, {"t": "bye"}], model, controller=ON if on else off)
    assert status == 0
    return model.told


@pytest.mark.parametrize(
    ("facts", "gained", "line"),
    [
        (_bought(2, BREAD, 60), {BREAD: 1}, "I now have: Bread from Mart."),
        ([_handed("2", BREAD, BOB, 60)], {BREAD: 1}, "I now have: Bread from Bob."),
        ([], {BREAD: 1}, "I now have: Bread."),
        ([_handed("2", BREAD, "77", 60)], {BREAD: 1}, "I now have: Bread."),
        # Bob sells me his own bread, in the shop.
        (_bought(2, BREAD, 60, seller=BOB), {BREAD: 1}, "I now have: Bread from Bob."),
        # Handed over by the shop's keeper though I bought nothing: nobody I know the name of.
        ([_handed("2", BREAD, SHOP, 60)], {BREAD: 1}, "I now have: Bread."),
        (
            [*_bought(2, BREAD, 60, buyer="77"), _handed("4", BREAD, SHOP, 60)],
            {BREAD: 1},
            "I now have: Bread.",
        ),
        ([], {BREAD: 1, SOUP: 3}, "I now have: Bread; Soup (2 more, 3 in all)."),
        ([], {SOUP: 1, BREAD: 2}, "I now have: Bread (2)."),
        # One eaten and another kind got in the same half minute: as many things as before, not the same ones.
        ([], {BREAD: 1}, "I now have: Bread."),
        (_bought(2, BREAD, 60, count=2), {BREAD: 2}, "I now have: Bread (2) from Mart."),
        (_bought(2, BREAD, 60), {BREAD: 2}, "I now have: Bread (2)."),
        (
            [*_bought(2, BREAD, 60), _handed("4", BREAD, BOB, 60)],
            {BREAD: 2},
            "I now have: Bread (2) from Mart and Bob.",
        ),
        ([_handed("2", BREAD, BOB, 60, to="77")], {BREAD: 1}, "I now have: Bread."),
        (
            [_handed("2", BREAD, BOB, 60)],
            {BREAD: 1, SOUP: 2},
            "I now have: Bread from Bob; Soup (1 more, 2 in all).",
        ),
    ],
    ids=[
        "a purchase",
        "a gift",
        "a pick-up",
        "a stranger",
        "bought from somebody I know",
        "from a keeper, not bought",
        "from a keeper while somebody else buys",
        "two kinds",
        "two of one",
        "swapped",
        "two bought",
        "one bought and one picked up",
        "one from each",
        "handed to somebody else",
        "one handed over beside one picked up",
    ],
)
def test_getting_an_item_is_told_once(
    tmp_path: Path, facts: list[dict[str, Any]], gained: dict[str, int], line: str
) -> None:
    told = _lockstep(
        tmp_path,
        _seen(step(30), {SOUP: 1}),
        _seen(step(60, *facts), gained),
        _seen(step(90), gained),
        _seen(step(120), gained),
    )
    assert told == [line]
    (record,) = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert (record.input.trigger.kind, record.input.trigger.speaker) == ("received", None)


def test_eating_and_unchanged_holdings_tell_nothing_nor_does_the_switch_off(tmp_path: Path) -> None:
    steps = [_seen(step(30 * n), {BREAD: held}) for n, held in ((1, 2), (2, 2), (3, 1), (4, 0))]
    assert _lockstep(tmp_path / "on", *steps) == []
    gains = [_seen(step(30), {}), _seen(step(60), {BREAD: 1})]
    assert _lockstep(tmp_path / "off", *gains, on=False) == []
    saved = (tmp_path / "off" / "store" / "alice.lockstep.json").read_text(encoding="utf-8")
    assert "received" not in saved


def test_what_came_while_asleep_is_told_on_waking_in_one_thought(tmp_path: Path) -> None:
    told = _lockstep(
        tmp_path,
        _seen(step(30), {}),
        _seen(step(60), {}, asleep=True),
        _seen(step(90, _handed("2", BREAD, BOB, 90)), {BREAD: 1}, asleep=True),
        _seen(step(120), {BREAD: 1, SOUP: 1}, asleep=True),
        _seen(step(150), {BREAD: 1, SOUP: 1}),
        _seen(step(180), {BREAD: 1, SOUP: 1}),
    )
    assert told == ["I notice that I am awake again.\nI now have: Bread from Bob; Soup."]


@pytest.mark.parametrize(
    ("kept", "lines"), [(2, ["I now have: Bread (2)."]), (1, ["I now have: Bread."]), (0, [])]
)
def test_a_line_said_to_me_goes_first_and_what_is_gone_by_then_is_not_told(
    tmp_path: Path, kept: int, lines: list[str]
) -> None:
    told = _lockstep(
        tmp_path,
        _seen(step(30), {}),
        _seen(step(60, spoke("2", speaker=BOB, at=60)), {BREAD: 2}),
        _seen(step(90), {BREAD: kept}, named=False),
        _seen(step(120), {BREAD: kept}, named=False),
    )
    assert "Bob said to me" in told[0] and "I now have" not in told[0]
    # The place it came from named it; the one I am in now does not.
    assert told[1:] == lines


@pytest.mark.parametrize(
    ("facts", "then", "line"),
    [
        # Given and gone again within one step: Bob is not the giver of what I pick up later.
        ([_handed("2", BREAD, BOB, 60)], 0, "I now have: Bread."),
        # Two bought, one eaten, one picked up: what I have is not all from the shop.
        (_bought(2, BREAD, 60, count=2), 2, "I now have: Bread (2)."),
        # One from each, one eaten: nobody can tell whose is left.
        ([*_bought(2, BREAD, 60), _handed("4", BREAD, BOB, 60)], 2, "I now have: Bread."),
    ],
    ids=["never seen", "one eaten, one picked up", "one of two eaten"],
)
def test_a_giver_is_not_named_for_what_i_got_another_way(
    facts: list[dict[str, Any]], then: int, line: str
) -> None:
    received = Received()
    people = {EntityId(PLACE): "Mart", EntityId(BOB): "Bob"}
    names = NameBook(cast(Any, None), dict[Any, Any](people))
    grows = 2 if line.startswith("I now have: Bread (2)") else 1
    told = ""
    for at, held in ((30, 0), (60, then), (90, min(then, 1)), (120, grows)):
        if at == 60:
            received.heard(_facts(*facts), EntityId(OBSERVER))
        notice = received.observed(_observed(at, {BREAD: held} if held else {}), names)
        told = "" if notice is None else notice.words
    assert told == line


def test_one_keeper_of_two_shops_is_not_one_giver() -> None:
    """Two bought in one shop and one in the other, and one eaten: nobody can tell where what is left comes from."""
    kiosk = EntityId("88")
    people = {EntityId(PLACE): "Mart", kiosk: "Kiosk"}
    names = NameBook(cast(Any, None), dict[Any, Any](people))
    sold, handed = _bought(4, BREAD, 70)
    sold["payload"]["payload"]["place"]["entity"] = kiosk
    received = Received()
    received.observed(_observed(30, {}), names)
    received.heard(
        _facts(*_bought(2, BREAD, 40, count=2), sold, handed),
        EntityId(OBSERVER),
    )
    notice = received.observed(_observed(90, {BREAD: 2}), names)
    assert notice is not None and notice.words == "I now have: Bread (2)."


def test_somebody_who_sells_is_not_the_shop_they_stand_in() -> None:
    names = NameBook(cast(Any, None), dict[Any, Any]({EntityId(PLACE): "Mart"}))

    def seen(at: int, held: dict[str, int]) -> Observation:
        frame = _seen(step(at), held)
        frame["observation"]["entities"].append(_entity("77", "person"))
        return Observation.model_validate(frame["observation"])

    received = Received()
    received.observed(seen(30, {}), names)
    received.heard(_facts(*_bought(2, BREAD, 60, seller="77")), EntityId(OBSERVER))
    notice = received.observed(seen(60, {BREAD: 1}), names)
    assert notice is not None and notice.words == "I now have: Bread."


def test_a_fact_that_runs_ahead_of_its_item_names_nobody_until_the_item_is_there() -> None:
    received, names = Received(), NameBook(cast(Any, None), dict[Any, Any]({EntityId(BOB): "Bob"}))
    received.observed(_observed(30, {}), names)
    received.heard(_facts(_handed("2", BREAD, BOB, 61)), EntityId(OBSERVER))
    # One I picked up myself is there first.
    picked = received.observed(_observed(60, {BREAD: 1}), names)
    assert picked is not None
    assert picked.words == "I now have: Bread."
    both = received.observed(_observed(62, {BREAD: 2}), names)
    assert both is not None
    assert both.words == "I now have: Bread (2)."


def test_a_thing_given_away_from_its_shop_is_called_as_i_remember_it() -> None:
    names = NameBook(cast(Any, None), {}, kinds={EntityId(BREAD): "Bread"})
    received = Received()
    received.observed(_observed(30, {}, named=False), names)
    got = received.observed(_observed(60, {BREAD: 1}, named=False), names)
    assert got is not None
    assert got.words == "I now have: Bread."


def test_a_greeting_goes_before_what_i_got_and_displaces_nothing(tmp_path: Path) -> None:
    arrives = _seen(step(90, _comes_in("4", 90)), {BREAD: 1})
    arrives["observation"]["affordances"] = [_talk_to_bob(True)]
    told = _lockstep(
        tmp_path,
        _seen(step(30, spoke("2", speaker=BOB, at=30)), {}),
        _seen(step(60), {}),
        arrives,
        _seen(step(120), {BREAD: 1}),
    )
    assert [line.splitlines()[0] for line in told[1:]] == [
        "Someone I know came into this place.",
        "I now have: Bread.",
    ]
    assert _counters(tmp_path)["superseded_triggers"] == 0


def test_without_an_answer_the_gain_waits_for_my_next_thought(tmp_path: Path) -> None:
    """The model's calls for the day are used up: what I got is not told, and it does not ask again at every step."""
    model, on = _Model(), ON | {"think_every_minutes": 0}
    held = {BREAD: 1}
    steps = [
        _seen(step(30, spoke("2", speaker=BOB, at=30)), {}),
        *(_seen(step(60 + 30 * n), held) for n in range(4)),
    ]
    frames = [hello(), *steps, {"t": "bye"}]
    status, _ = serve(tmp_path, frames, model, controller=on, budgets={"calls_per_world_day": 1})
    assert (status, len(model.told)) == (0, 1)
    outcomes = [
        record.record.outcome
        for record in read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    ]
    assert outcomes == ["chose", "budget"], "asked once, not at each step"

    # The next day I wake, and there is one thought.
    again = [
        hello() | {"since": {"alice": "2"}},
        _seen(step(86_430), held, asleep=True),
        _seen(step(86_460), held),
        _seen(step(86_490), held),
        {"t": "bye"},
    ]
    serve(tmp_path, again, model, controller=on, budgets={"calls_per_world_day": 1})
    assert model.told[1:] == ["I notice that I am awake again.\nDay 1 00:01: I now have: Bread."]


def test_what_waited_without_an_answer_is_told_once_the_model_answers_again(tmp_path: Path) -> None:
    """Two calls a day, and Bob speaks once a day: the bread is told the next day, with its own time."""
    model, day = _Model(), 86_400
    steps = [
        _seen(step(30, spoke("2", speaker=BOB, at=30)), {}),
        _seen(step(60, spoke("4", speaker=BOB, at=60)), {}),
        *(_seen(step(90 + 30 * n), ONE) for n in range(3)),
        _seen(step(day + 30, spoke("6", speaker=BOB, at=day + 30)), ONE),
        *(_seen(step(day + 60 + 30 * n), ONE) for n in range(3)),
    ]
    frames = [hello(), *steps, {"t": "bye"}]
    status, _ = serve(tmp_path, frames, model, controller=ON, budgets={"calls_per_world_day": 2})
    assert status == 0
    assert model.told[3:] == ["Day 1 00:01: I now have: Bread."]
    outcomes = [
        record.record.outcome
        for record in read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    ]
    assert outcomes == ["chose", "chose", "budget", "chose", "chose"]


def test_what_an_unanswered_consult_held_joins_a_thought_and_a_new_gain_raises_one() -> None:
    received, names = Received(), NameBook(cast(Any, None), {})
    received.observed(_observed(30, {}), names)
    first = received.observed(_observed(60, {BREAD: 1}), names)
    assert first is not None
    assert not first.joins
    received.consulted(_got(first.words))
    assert received.observed(_observed(61, {BREAD: 1}), names) is None, "it is being told"
    received.ended(answered=False)
    again = received.observed(_observed(90, {BREAD: 1}), names)
    assert again is not None
    late = "Day 1 00:01: I now have: Bread."
    assert again == (late, "", True)
    pending = Pending()
    pending.add(_got(again.words), 90, 0.0, instead_of="", joins=True)
    assert pending.held() == ()
    pending.offer(_got("").model_copy(update={"kind": "feeling", "words": "Hungry."}), 90, 0.0)
    pending.add(_got(again.words), 90, 0.0, instead_of="", joins=True)
    assert [waiting.trigger.words for waiting in pending.held()] == [f"Hungry.\n{late}"]
    more = received.observed(_observed(120, {BREAD: 1, SOUP: 1}), names)
    assert more is not None
    assert more == (f"{late}\nI now have: Soup.", late, False)
    pending.add(_got(more.words), 120, 0.0, instead_of=late)
    assert [each.trigger.words for each in pending.held()] == [
        f"Hungry.\n{late}\nI now have: Soup."
    ]


def test_what_a_running_consult_does_not_say_is_not_told_by_it() -> None:
    """Bread's thought fails after soup has come and its line waits: that line says soup, so soup is what it tells."""
    received, names = Received(), NameBook(cast(Any, None), {})
    received.observed(_observed(30, {}), names)
    for at, held in ((60, ONE), (90, BOTH)):
        notice = received.observed(_observed(at, held), names)
        assert notice is not None
        if at == 60:
            received.consulted(_got(notice.words))
    received.ended(answered=False)
    received.consulted(_got("I now have: Soup."))
    received.ended(answered=True)
    late = received.observed(_observed(120, BOTH), names)
    assert late == ("Day 1 00:01: I now have: Bread.", "", False)


def test_two_thoughts_that_failed_leave_two_lines_the_older_first() -> None:
    received, names = Received(), NameBook(cast(Any, None), {})
    received.observed(_observed(30, {}), names)
    bread = received.observed(_observed(60, ONE), names)
    assert bread is not None
    received.consulted(_got(bread.words))
    received.observed(_observed(120, BOTH), names)
    received.ended(answered=False)
    # Soup is news, so it may ask, and what came back goes with it.
    both = received.observed(_observed(121, BOTH), names)
    assert both is not None
    assert both == (
        "Day 1 00:01: I now have: Bread.\nI now have: Soup.",
        "I now have: Soup.",
        False,
    )

    received.consulted(_got("I now have: Soup."))  # words that hold only a part of it tell none
    assert received.observed(_observed(122, BOTH), names) == (both.words, both.words, False)
    received.consulted(_got(f"Hungry.\n{both.words}"))
    received.ended(answered=False)
    late = received.observed(_observed(150, BOTH), names)
    lines = "Day 1 00:01: I now have: Bread.\nDay 1 00:02: I now have: Soup."
    assert late == (lines, "", True)

    pending = Pending()
    pending.offer(_got("").model_copy(update={"kind": "feeling", "words": "Hungry."}), 150, 0.0)
    pending.add(_got(lines), 150, 0.0, instead_of="")
    pending.add(_got(lines), 180, 0.0, instead_of=lines)
    assert [each.trigger.words for each in pending.held()] == [f"Hungry.\n{lines}"]


@pytest.mark.parametrize("first", ["interrupted", "failed"])
def test_two_thoughts_that_end_badly_between_two_observations_lose_nothing(first: str) -> None:
    received, names = Received(), NameBook(cast(Any, None), {})
    received.observed(_observed(30, {}), names)
    received.observed(_observed(60, ONE), names)
    received.consulted(_got(GOT_BREAD))
    received.observed(_observed(90, BOTH), names)
    if first == "interrupted":
        received.give_back()
        received.consulted(_got("I now have: Soup."))
        received.ended(answered=False)
        lines = "Day 1 00:01: I now have: Soup.\nI now have: Bread."
    else:
        received.ended(answered=False)
        received.consulted(_got("I now have: Soup."))
        received.give_back()
        lines = "Day 1 00:01: I now have: Bread.\nI now have: Soup."
    assert received.observed(_observed(120, BOTH), names) == (lines, "", False)


def test_what_comes_back_is_added_to_what_i_got_meanwhile() -> None:
    received = Received()
    people = {EntityId(PLACE): "Mart", EntityId(BOB): "Bob"}
    names = NameBook(cast(Any, None), dict[Any, Any](people))
    received.observed(_observed(30, {}), names)
    received.heard(_facts(*_bought(2, BREAD, 60)), EntityId(OBSERVER))
    received.observed(_observed(60, ONE), names)
    received.consulted(_got("I now have: Bread from Mart."))
    received.heard(_facts(_handed("4", BREAD, BOB, 90)), EntityId(OBSERVER))
    meanwhile = received.observed(_observed(90, {BREAD: 2, SOUP: 1}), names)
    assert meanwhile is not None
    assert meanwhile.words == "I now have: Bread (1 more, 2 in all) from Bob; Soup."
    received.give_back()
    # Nothing here names what I hold: the names are the ones each came with.
    every = received.observed(_observed(120, {BREAD: 2, SOUP: 1}, named=False), names)
    assert every is not None
    assert (every.words, every.joins) == ("I now have: Bread (2) from Mart and Bob; Soup.", False)


def test_of_what_is_late_and_what_is_new_the_older_is_gone_first() -> None:
    received, names = Received(), NameBook(cast(Any, None), {})
    received.observed(_observed(30, {}), names)
    received.observed(_observed(60, {BREAD: 2}), names)
    received.consulted(_got("I now have: Bread (2)."))
    received.ended(answered=False)
    received.observed(_observed(90, {BREAD: 3}), names)
    lines = [
        notice and notice.words
        for notice in (
            received.observed(_observed(120, {BREAD: held}), names) for held in (3, 2, 1, 0)
        )
    ]
    assert lines == [
        "Day 1 00:01: I now have: Bread (2).\nI now have: Bread (1 more, 3 in all).",
        "Day 1 00:01: I now have: Bread.\nI now have: Bread (1 more, 2 in all).",
        "I now have: Bread.",
        "",
    ]


@pytest.mark.parametrize("while_away", [False, True])
def test_a_run_that_starts_again_compares_with_what_it_last_saw(
    tmp_path: Path, while_away: bool
) -> None:
    fact = spoke("2", speaker="77", listener="78", at=30)
    _lockstep(tmp_path, _seen(step(30, fact), {BREAD: 1}))
    now = {BREAD: 1, SOUP: 1} if while_away else {BREAD: 1}
    told = _lockstep(tmp_path, _seen(step(60), now), _seen(step(90), now), since="2")
    assert told == (["I now have: Soup."] if while_away else [])


def test_a_gain_that_grows_or_goes_while_it_waits_is_told_as_it_is_then() -> None:
    """A consult is running, so what I got waits; what else I notice keeps its place in the same thought."""

    pending = Pending()
    pending.offer(_got("").model_copy(update={"kind": "feeling", "words": "Hungry."}), 0, 0.0)
    pending.add(_got("One."), 0, 0.0, instead_of="")
    pending.add(_got("Two."), 30, 0.0, instead_of="One.")
    assert [waiting.trigger.words for waiting in pending.held()] == ["Hungry.\nTwo."]
    pending.add(_got(""), 60, 0.0, instead_of="Two.")
    assert [waiting.trigger.words for waiting in pending.held()] == ["Hungry."]
    assert pending.superseded == 0

    received, names = Received(), NameBook(cast(Any, None), {})
    seen = [_observed(30 * n, held) for n, held in enumerate(({}, {BREAD: 1}, {}, {}))]
    assert [received.observed(each, names) for each in seen] == [
        None,
        ("I now have: Bread.", "", False),
        ("", "I now have: Bread.", False),
        None,
    ]

    alone = Pending()
    for words, earlier in (("One.", ""), ("", "One."), ("", "")):
        alone.add(_got(words), 0, 0.0, instead_of=earlier)
    assert alone.held() == ()


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


def _frame(seq: int, at: int, held: dict[str, int]) -> str:
    head = {"t": "observation", "seq": seq, "revision": 1, "acted_through": None}
    return json.dumps(head | {"observation": _seen(step(at), held)["observation"]})


async def _hosted(tmp_path: Path, model: _Model, *frames: str) -> list[str]:
    """One life of a hosted seat, which ends with the last frame; `_Stuck` lets go of its first call then."""
    link = Link(_welcome_at_scale(12), frames[0])
    runner = _runner(tmp_path, ScriptedServer(link), model, FakeClock(), notice_received=True)
    task = asyncio.create_task(runner.run())
    await until(lambda: "join" in link.kinds(), "the join")
    await _settle()
    for frame in frames[1:]:
        if frame == ANSWER:
            assert isinstance(model, _Stuck)
            model.answer.set()
        else:
            link.say(frame)
        await _settle()
    await _stop(task)
    return model.told


ANSWER = "the model answers"


class _Stuck(_Model):
    """Its first call waits until `answer` is set; the others answer at once."""

    def __init__(self) -> None:
        super().__init__()
        self.answer = asyncio.Event()

    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        done = await super().complete(request)
        if len(self.told) == 1:
            await self.answer.wait()
        return done


ONE, TWO, BOTH = {BREAD: 1}, {BREAD: 2}, {BREAD: 1, SOUP: 1}
GOT_BREAD = "I now have: Bread."


def test_a_hosted_seat_tells_a_gain_once_and_remembers_what_it_saw(tmp_path: Path) -> None:
    # The first life ends right after the answer: that it was told is kept then, not at some later observation.
    first = _hosted(tmp_path, _Model(), _frame(1, 30, {}), _frame(2, 60, ONE))
    assert run(first) == [GOT_BREAD]
    second = _hosted(tmp_path, _Model(), _frame(1, 120, BOTH), _frame(2, 150, BOTH))
    assert run(second) == ["I now have: Soup."]


def test_a_hosted_seat_keeps_what_it_saw_though_it_told_nothing(tmp_path: Path) -> None:
    assert run(_hosted(tmp_path, _Model(), _frame(1, 30, ONE))) == []
    assert run(_hosted(tmp_path, _Model(), _frame(1, 60, BOTH))) == ["I now have: Soup."]


def test_a_hosted_gift_names_its_giver_also_when_the_history_is_sent_again(tmp_path: Path) -> None:
    bought, given = _bought(2, BREAD, 50), _handed("4", BREAD, BOB, 125)
    first = _hosted(
        tmp_path,
        _Model(),
        _frame(1, 30, {}),
        perceived("3", *bought),
        _frame(2, 45, {}),  # the fact runs ahead of the observation that shows the bread
        _frame(3, 60, ONE),
    )
    assert run(first) == ["I now have: Bread from Mart."]
    second = _hosted(
        tmp_path,
        _Model(),
        _frame(1, 120, ONE),
        perceived("4", *bought, given),
        _frame(2, 130, TWO),
    )
    assert run(second) == ["I now have: Bread (1 more, 2 in all) from Bob."]


def test_a_giver_heard_of_just_before_the_process_ended_is_still_known(tmp_path: Path) -> None:
    given = perceived("2", _handed("2", BREAD, BOB, 50))
    assert run(_hosted(tmp_path, _Model(), _frame(1, 30, {}), given)) == []
    assert run(_hosted(tmp_path, _Model(), _frame(1, 60, ONE))) == ["I now have: Bread from Bob."]


def test_a_history_from_before_i_looked_names_nobody(tmp_path: Path) -> None:
    long_ago = perceived("3", *_bought(2, BREAD, 10))
    told = _hosted(tmp_path, _Model(), _frame(1, 30, {}), long_ago, _frame(2, 60, ONE))
    assert run(told) == [GOT_BREAD]


class _Down(_Model):
    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        await super().complete(request)
        return BackendFailure(reason="unauthorized")


def test_a_hosted_model_that_does_not_answer_is_asked_once_and_the_gain_is_kept(
    tmp_path: Path,
) -> None:
    frames = [_frame(1, 30, {}), *(_frame(2 + n, 60 + n, ONE) for n in range(5))]
    assert run(_hosted(tmp_path, _Down(), *frames)) == [GOT_BREAD]
    # Another gain is news again, and what was not told is told with it.
    told = _hosted(tmp_path, _Model(), _frame(1, 90, ONE), _frame(2, 120, BOTH))
    assert run(told) == ["Day 1 00:01: I now have: Bread.\nI now have: Soup."]


class _FailsFirst(_Stuck):
    async def complete(self, request: CompletionRequest) -> Completion | BackendFailure:
        done = await super().complete(request)
        return BackendFailure(reason="unauthorized") if len(self.told) == 1 else done


def test_a_hosted_gain_is_not_lost_behind_one_that_came_while_its_thought_failed(
    tmp_path: Path,
) -> None:
    async def scenario() -> list[str]:
        frames = _frame(1, 30, {}), _frame(2, 60, ONE), _frame(3, 61, BOTH), ANSWER
        after = _frame(4, 90, BOTH), _frame(5, 91, BOTH)
        return await _hosted(tmp_path, _FailsFirst(), *frames, *after)

    told = run(scenario())
    assert told == [GOT_BREAD, "I now have: Soup.", "Day 1 00:01: I now have: Bread."]


def test_what_an_interrupted_thought_held_is_told_after_the_words_that_interrupted_it(
    tmp_path: Path,
) -> None:
    async def scenario() -> list[str]:
        return await _hosted(
            tmp_path,
            _Stuck(),
            _frame(1, 30, {}),
            _frame(2, 60, ONE),
            _frame(3, 61, ONE),
            perceived("2", spoke("2", speaker=BOB, at=62)),
            _frame(4, 63, ONE),
            _frame(5, 64, ONE),
        )

    told = run(scenario())
    assert "Bob said to me" in told[1]
    assert [told[0], *told[2:]] == [GOT_BREAD, GOT_BREAD]


def test_what_is_being_told_is_not_queued_again(tmp_path: Path) -> None:
    async def scenario() -> list[str]:
        gain, meanwhile = _frame(2, 60, ONE), _frame(3, 61, ONE)
        after = _frame(4, 62, ONE)
        return await _hosted(tmp_path, _Stuck(), _frame(1, 30, {}), gain, meanwhile, ANSWER, after)

    assert run(scenario()) == [GOT_BREAD]


def test_a_process_that_dies_while_it_tells_has_not_told(tmp_path: Path) -> None:
    async def dies() -> list[str]:
        frames = _frame(1, 30, {}), _frame(2, 60, ONE), _frame(3, 61, BOTH)
        return await _hosted(tmp_path, _Stuck(), *frames)

    assert run(dies()) == [GOT_BREAD]
    after = _hosted(tmp_path, _Model(), _frame(1, 90, BOTH), _frame(2, 120, BOTH))
    assert run(after) == ["I now have: Bread; Soup."]

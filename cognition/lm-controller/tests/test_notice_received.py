"""Getting an item is a change I notice (`received`, `pr-da-words-and-act.md` D-DA-3, T-12; `ARC-402`).

A scripted run plays `mineworld run --cognition`'s side of the pipe, so what I hold at each step is a literal:

```text
once      a purchase, a gift and a pick-up each make one consult, with the giver where a fact names one
none      eating, unchanged holdings, the first observation, and the switch off
asleep    what came in the night is told once, on waking, in the one thought that waking prompts
waits     a person's line goes first; the gain is told after it, and not when it is gone by then
kept      a run or a hosted seat that starts again compares with what it last saw
```
"""

from __future__ import annotations

import asyncio
import json
from pathlib import Path
from typing import Any, cast

import pytest
from mineworld_sdk.wire.contract import Observation
from mineworld_sdk.wire.ids import EventId
from scripted_seat import OBSERVER, PLACE, FakeClock, Link, ScriptedServer, spoke, until
from support import completion, run
from test_lockstep_seat import NOTHING, hello, serve, step
from test_speaking_hold import (
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.backend.model import Completion, CompletionRequest
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.prompt import Trigger
from mineworld_cognition.controller.received import Received
from mineworld_cognition.controller.triggers import Pending
from mineworld_cognition.memory.names import NameBook

ON: dict[str, object] = {"notice_received": True, "think_every_minutes": 0}
BREAD, SOUP = "19", "20"
SHOP, BOB = "30", "5"
NAMES = {BREAD: "Bread", SOUP: "Soup"}


class _Model:
    def __init__(self) -> None:
        self.told: list[str] = []
        """What each consult said had just happened."""

    async def complete(self, request: CompletionRequest) -> Completion:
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
            _entity(PLACE, "place", _record(PLACE, "item-catalogue", {"kinds": kinds})),
            _entity(SHOP, "organization", _record(SHOP, "display-name", {"name": "Mart"})),
            _entity(BOB, "person", _record(BOB, "display-name", {"name": "Bob"})),
        ]
    frame["observation"]["entities"] = entities
    return frame


def _handed(event: str, item: str, giver: str, at: int) -> dict[str, Any]:
    """`items-transferred`: `giver` handed me one `item`."""
    payload = {
        "from": {"entity": giver, "entity_type": "person"},
        "to": {"entity": OBSERVER, "entity_type": "person"},
        "item": _item(item),
        "count": 1,
    }
    body = {"event_type": "items-transferred", "schema_version": 1, "payload": payload}
    fact = spoke(event, speaker=giver, at=at)
    return fact | {"event_type": "items-transferred", "payload": body}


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
        ([_handed("2", BREAD, SHOP, 60)], {BREAD: 1}, "I now have: Bread from Mart."),
        ([_handed("2", BREAD, BOB, 60)], {BREAD: 1}, "I now have: Bread from Bob."),
        ([], {BREAD: 1}, "I now have: Bread."),
        ([_handed("2", BREAD, "77", 60)], {BREAD: 1}, "I now have: Bread."),
        ([], {BREAD: 1, SOUP: 3}, "I now have: Bread; Soup (2 more, 3 in all)."),
        ([], {SOUP: 1, BREAD: 2}, "I now have: Bread (2)."),
        # One eaten and another kind got in the same half minute: as many things as before, not the same ones.
        ([], {BREAD: 1}, "I now have: Bread."),
    ],
    ids=["a purchase", "a gift", "a pick-up", "a stranger", "two kinds", "two of one", "swapped"],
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

    def got(words: str) -> Trigger:
        return Trigger(event=EventId("2"), kind="received", speaker=None, words=words)

    pending = Pending()
    pending.offer(got("").model_copy(update={"kind": "feeling", "words": "Hungry."}), 0, 0.0)
    pending.add(got("One."), 0, 0.0, instead_of="")
    pending.add(got("Two."), 30, 0.0, instead_of="One.")
    assert [waiting.trigger.words for waiting in pending.held()] == ["Hungry.\nTwo."]
    pending.add(got(""), 60, 0.0, instead_of="Two.")
    assert [waiting.trigger.words for waiting in pending.held()] == ["Hungry."]
    assert pending.superseded == 0

    received, names = Received(), NameBook(cast(Any, None), {})
    seen = [
        Observation.model_validate(_seen(step(30 * n), held)["observation"])
        for n, held in enumerate(({}, {BREAD: 1}, {}, {}))
    ]
    assert [received.observed(each, names) for each in seen] == [
        None,
        ("I now have: Bread.", ""),
        ("", "I now have: Bread."),
        None,
    ]

    alone = Pending()
    for words, earlier in (("One.", ""), ("", "One."), ("", "")):
        alone.add(got(words), 0, 0.0, instead_of=earlier)
    assert alone.held() == ()


# ── Hosted ────────────────────────────────────────────────────────────────────────────────────────


def _frame(seq: int, at: int, held: dict[str, int]) -> str:
    head = {"t": "observation", "seq": seq, "revision": 1, "acted_through": None}
    return json.dumps(head | {"observation": _seen(step(at), held)["observation"]})


def test_a_hosted_seat_tells_a_gain_once_and_remembers_what_it_saw(tmp_path: Path) -> None:
    async def life(*frames: str) -> list[str]:
        model = _Model()
        link = Link(_welcome_at_scale(12), frames[0])
        runner = _runner(tmp_path, ScriptedServer(link), model, FakeClock(), notice_received=True)
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in link.kinds(), "the join")
        await _settle()
        for frame in frames[1:]:
            link.say(frame)
            await _settle()
        await _stop(task)
        return model.told

    bread, both = {BREAD: 1}, {BREAD: 1, SOUP: 1}
    first = life(_frame(1, 30, {}), _frame(2, 60, bread), _frame(3, 90, bread))
    assert run(first) == ["I now have: Bread."]
    assert run(life(_frame(1, 120, both), _frame(2, 150, both))) == ["I now have: Soup."]

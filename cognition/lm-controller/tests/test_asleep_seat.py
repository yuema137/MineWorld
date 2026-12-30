"""A seat whose person sleeps (`pr-asleep-perception.md` T7, T8, T13; `ARC-408`).

```text
new day      a daily work is prompted once a day, at the first look awake: at midnight, or after waking; a stop in the
             night and a stop just after lose nothing and repeat nothing, in lockstep and hosted
times        what reached somebody asleep has no time on their page; what they know the time of keeps it
consults     asleep, a line to me is a thought, and what I notice of my body waits for my waking
```

The world decides what a sleeper learns, so nothing here holds a fact back: a script sends what the world would."""

from __future__ import annotations

import asyncio
import json
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import Any

import pytest
from memory_fixtures import ALICE, BOB, CAFE, conversation_ended, fact, open_view, spoke
from mineworld_sdk.wire.contract import Observation, PerceivedEvent
from mineworld_sdk.wire.ids import ActionTypeId, EventId, JsonValue
from scripted_seat import PLACE, FakeClock, Link, ScriptedServer, until
from scripted_seat import spoke as heard
from support import run
from test_lockstep_seat import hello, serve, step
from test_notice_received import (
    _Model,  # pyright: ignore[reportPrivateUsage]
    _seen,  # pyright: ignore[reportPrivateUsage]
)
from test_speaking_hold import (
    _runner,  # pyright: ignore[reportPrivateUsage]
    _settle,  # pyright: ignore[reportPrivateUsage]
    _stop,  # pyright: ignore[reportPrivateUsage]
    _welcome_at_scale,  # pyright: ignore[reportPrivateUsage]
)

from mineworld_cognition.config import FillConfig
from mineworld_cognition.controller import fill
from mineworld_cognition.controller.fill import Fillable, FillPayload, FillShown
from mineworld_cognition.controller.log import read_decisions
from mineworld_cognition.controller.new_day import day_of
from mineworld_cognition.controller.situation import observer_asleep
from mineworld_cognition.memory.ingest import ingest
from mineworld_cognition.memory.names import NameBook
from mineworld_cognition.memory.nights import NIGHTS_META, Nights
from mineworld_cognition.memory.retrieve import RecallQuery, retrieve

DAY, HOUR = 86_400, 3_600
CHORES = "The hens want feeding."
QUIET: dict[str, object] = {"think_every_minutes": 0}


class _Chores:
    """A daily work of the test's own: no pack has it, and its line is its own."""

    action_type = ActionTypeId("feed-hens")
    key = "hens"
    new_day = CHORES

    def listed(
        self, observation: Observation, names: NameBook, settings: FillConfig
    ) -> FillShown | None:
        return FillShown()

    def section(self, number: str, shown: FillShown) -> tuple[str, ...]:
        return (f"{number}: feed the hens",)

    def schema(self) -> dict[str, JsonValue]:
        return {"type": ["string", "null"]}

    def check(self, content: JsonValue, shown: FillShown) -> FillPayload:
        return FillPayload(action_type=self.action_type, target=None, payload={})

    def delivered(self, content: JsonValue) -> str | None:
        return None


@pytest.fixture
def chores(monkeypatch: pytest.MonkeyPatch) -> None:
    listed = (Fillable(number="F1", filler=_Chores(), shown=FillShown()),)

    def while_awake(observation: Observation, *_: object) -> tuple[Fillable, ...]:
        """The world offers the work to nobody asleep."""
        return () if observer_asleep(observation) else listed

    monkeypatch.setattr(fill, "listed", while_awake)


def _look(at: int, *facts: dict[str, Any], asleep: bool = False) -> dict[str, Any]:
    """What the clerk sees at `at`; the place shows the day."""
    seen = _seen(step(at, *facts), {}, asleep=asleep)
    record = {
        "entity": PLACE,
        "component_type": "calendar-day",
        "schema_version": 1,
        "payload": {"day_start": at // DAY * DAY},
    }
    where: dict[str, Any] = {"id": PLACE, "entity_type": "place", "location": None, "tags": []}
    seen["observation"]["entities"].append(where | {"components": [record]})
    return seen


type Sight = tuple[int, bool]
"""When the seat looked, and whether asleep."""


def _lockstep(home: Path, sights: Sequence[Sight]) -> list[str]:
    model = _Model()
    stored = home / "store" / "alice.lockstep.json"
    cursor = json.loads(stored.read_text(encoding="utf-8"))["cursor"] if stored.exists() else None
    looks = [_look(at, asleep=asleep) for at, asleep in sights]
    if (
        cursor is None
    ):  # as in a real world, where the seat has learned something before its first night
        looks[0] = _look(sights[0][0], heard("2", speaker="5", listener="6", at=sights[0][0]))
    frames = [hello() | {"since": {"alice": cursor}}, *looks, {"t": "bye"}]
    status, _ = serve(home, frames, model, controller=QUIET)
    assert status == 0
    return model.told


def _hosted(home: Path, sights: Sequence[Sight]) -> list[str]:
    async def life() -> list[str]:
        model = _Model()
        head = {"t": "observation", "revision": 1, "acted_through": None}
        frames = [
            json.dumps(head | {"seq": seq, "observation": _look(at, asleep=asleep)["observation"]})
            for seq, (at, asleep) in enumerate(sights, 1)
        ]
        link = Link(_welcome_at_scale(12), frames[0])
        runner = _runner(home, ScriptedServer(link), model, FakeClock())
        task = asyncio.create_task(runner.run())
        await until(lambda: "join" in link.kinds(), "the join")
        await _settle()
        for frame in frames[1:]:
            link.say(frame)
            await _settle()
        await _stop(task)
        return model.told

    return run(life(), timeout_s=30)


type Life = Callable[[Path, Sequence[Sight]], list[str]]
"""One life of the seat, and what its model was told."""
AWAKE, ASLEEP = False, True
EVENING, MIDNIGHT = DAY - HOUR, DAY + 30
MORNING = DAY + 7 * HOUR
NIGHTS: dict[str, tuple[Sequence[Sight], int]] = {
    "awake at midnight": (
        [(EVENING, AWAKE), (MIDNIGHT, AWAKE), (MIDNIGHT + 30, AWAKE), (MORNING, AWAKE)],
        1,
    ),
    "asleep at midnight": (
        [(EVENING, AWAKE), (MIDNIGHT, ASLEEP), (MORNING, AWAKE), (MORNING + 30, AWAKE)],
        1,
    ),
    "three days slept through": (
        [(EVENING, AWAKE), (MIDNIGHT, ASLEEP), (3 * DAY, ASLEEP), (3 * DAY + 30, AWAKE)],
        1,
    ),
    "never awake again": ([(EVENING, AWAKE), (MIDNIGHT, ASLEEP), (MORNING, ASLEEP)], 0),
    "no midnight": ([(HOUR, AWAKE), (EVENING, AWAKE)], 0),
}


@pytest.mark.usefixtures("chores")
@pytest.mark.parametrize("asleep", [AWAKE, ASLEEP])
def test_words_said_to_me_as_the_day_begins_come_first_and_the_day_is_not_lost(
    tmp_path: Path, asleep: bool
) -> None:
    model = _Model()
    at = MORNING if asleep else MIDNIGHT
    looks = [_look(EVENING), _look(MIDNIGHT, asleep=True)] if asleep else [_look(EVENING)]
    looks += [_look(at, heard("2", speaker="5", at=at)), _look(at + 30), _look(at + 60)]
    assert serve(tmp_path, [hello(), *looks, {"t": "bye"}], model, controller=QUIET)[0] == 0
    assert "said to me" in model.told[0]
    assert [_days([words]) for words in model.told] == [0, 1]


def _days(told: Sequence[str]) -> int:
    """How often a thought was about the day; waking is an occasion of its own."""
    return sum(words.split("\n").count(CHORES) for words in told)


@pytest.mark.usefixtures("chores")
@pytest.mark.parametrize("life", [_lockstep, _hosted])
@pytest.mark.parametrize("night", NIGHTS)
def test_a_new_day_prompts_a_daily_work_once_and_at_waking_after_a_night(
    tmp_path: Path, life: Life, night: str
) -> None:
    sights, times = NIGHTS[night]
    assert _days(life(tmp_path, sights)) == times


@pytest.mark.usefixtures("chores")
@pytest.mark.parametrize("life", [_lockstep, _hosted])
@pytest.mark.parametrize("cut", [1, 2, 3])
@pytest.mark.parametrize("night", ["awake at midnight", "asleep at midnight"])
def test_a_stop_in_the_night_or_just_after_it_neither_loses_the_day_nor_repeats_it(
    tmp_path: Path, life: Life, night: str, cut: int
) -> None:
    sights, times = NIGHTS[night]
    assert _days([*life(tmp_path, sights[:cut]), *life(tmp_path, sights[cut:])]) == times


@pytest.mark.usefixtures("chores")
def test_the_world_saying_that_a_day_began_is_no_second_occasion(tmp_path: Path) -> None:
    """The fact at midnight still reaches somebody awake; the day they see is what counts."""
    began: dict[str, Any] = heard("2", speaker="5", listener="6", at=MIDNIGHT) | {
        "event_type": "day-began",
        "payload": {"event_type": "day-began", "schema_version": 1, "payload": {"day": 1}},
        "visibility": "public",
        "subjects": [],
        "participants": [],
    }
    model = _Model()
    frames = [hello(), _look(EVENING), _look(MIDNIGHT, began), _look(MIDNIGHT + 30), {"t": "bye"}]
    assert serve(tmp_path, frames, model, controller=QUIET)[0] == 0
    assert _days(model.told) == 1


def test_a_world_without_a_calendar_shows_no_day() -> None:
    bare = Observation.model_validate(_seen(step(DAY), {})["observation"])
    assert day_of(bare) is None


def test_asleep_a_line_to_me_is_a_thought_and_my_body_waits_for_my_waking(tmp_path: Path) -> None:
    """In a world where words wake nobody, somebody asleep is asked about a line to them, and about no more."""
    model = _Model()
    line = heard("2", speaker="5", at=2 * HOUR)
    frames = [
        hello(),
        _look(HOUR),
        _look(2 * HOUR, line, asleep=True),
        _look(3 * HOUR, asleep=True),
        _look(4 * HOUR),
        {"t": "bye"},
    ]
    assert serve(tmp_path, frames, model, controller=QUIET)[0] == 0
    decisions = read_decisions(tmp_path / "store" / "alice.decisions.jsonl")
    assert [each.input.trigger.kind for each in decisions] == ["spoken_to", "feeling"]
    assert decisions[0].input.situation.asleep_since is not None


# ── T-13: when something was, for somebody who slept ──────────────────────────────────────────────

NIGHT = DAY + 23 * HOUR
PAID = NIGHT + 4 * HOUR + 600
WAKES = NIGHT + 5 * HOUR
OWN: dict[str, Any] = {"subjects": [ALICE], "participants": [ALICE]}
PERSON: dict[str, JsonValue] = {"entity": str(ALICE), "entity_type": "person"}


def _alarm(event: int, *, closed: bool) -> PerceivedEvent:
    body: dict[str, JsonValue] = {"person": PERSON, "alarm": NIGHT + 8 * HOUR}
    if closed:
        body["senses_closed"] = True
    return fact(event, NIGHT, "alarm-set", body, **OWN, place=None)


def _wage(event: int, at: int) -> PerceivedEvent:
    """The world's own doing: a wage falls due by the clock, and nobody asked for it."""
    paid = fact(event, at, "wage-due", {}, **OWN, place=None)
    due: dict[str, Any] = {"caused_by": {"process": "3"}}
    wording: dict[str, Any] = {"text": "I am owed my wage.", "refs": [], "rule": None}
    return PerceivedEvent.model_validate(paid.model_dump(mode="json") | due | {"wording": wording})


def _night(*, closed: bool = True, wakes: bool = True) -> list[PerceivedEvent]:
    """A talk just before sleep, stated in it; a wage in the night; a line that wakes her; and she walks off a second
    before the world says that she woke."""
    facts = [
        spoke(10, NIGHT - 120, BOB, ALICE, "Good night.", CAFE),
        _alarm(11, closed=closed),
        conversation_ended(12, NIGHT + 60, BOB, ALICE, CAFE, NIGHT - 120, NIGHT - 120, 1),
        _wage(13, PAID),
    ]
    if wakes:
        cafe: JsonValue = {"entity": str(CAFE), "entity_type": "place"}
        walk: JsonValue = {"person": PERSON, "destination": {"place": {"place": cafe}}}
        facts += [
            fact(14, WAKES - 1, "walk-started", walk, **OWN, place=CAFE, decision="7"),
            spoke(15, WAKES, BOB, ALICE, "Get up!", CAFE),
            fact(16, WAKES, "woke", {"person": PERSON, "why": "spoken"}, **OWN, place=CAFE),
            _wage(17, WAKES + HOUR),
        ]
    return facts


def _page(facts: Sequence[PerceivedEvent], at: int, *, cut: int = 0) -> list[str]:
    store = open_view()
    for part in (facts[:cut], facts[cut:]):
        if part:
            ingest(store, part, part[-1].id)
    return [line.text for line in retrieve(store, RecallQuery(at=at)).lines]


def _of(page: Sequence[str], words: str) -> list[str]:
    return [line for line in page if words in line]


@pytest.mark.parametrize("cut", [0, 1, 2, 3, 5, 6])
def test_what_reached_me_asleep_has_no_time_and_what_i_know_the_time_of_keeps_it(cut: int) -> None:
    """However the facts were cut into frames."""
    page = _page(_night(), WAKES + HOUR + 60, cut=cut)
    wages = _of(page, "I am owed my wage.")
    assert "While I slept: I am owed my wage." in wages, page
    assert "Day 3 05:00: I am owed my wage." in wages, page
    assert not _of(page, "03:10"), page
    assert _of(page, "«Get up!»")[0].startswith("Day 3 04:00: "), page
    assert _of(page, "I set out")[0].startswith("Day 3 03:59: "), page
    talked = _of(page, "talked with")
    assert talked and "22:58" in talked[0], page
    assert not talked[0].startswith(("Day", "While")), page


def test_a_thought_in_mid_sleep_reads_the_same_words() -> None:
    page = _page(_night(wakes=False), PAID + 60)
    assert "While I slept: I am owed my wage." in page
    assert not _of(page, "03:10"), page


def test_a_sleep_that_leaves_the_senses_open_keeps_every_time() -> None:
    page = _page(_night(closed=False), WAKES + HOUR + 60)
    assert "Day 3 03:10: I am owed my wage." in page, page
    assert not _of(page, "While I slept"), page


def test_what_is_kept_of_a_night_is_its_ends_and_the_facts_whose_time_i_know() -> None:
    store = open_view()
    facts = _night()
    ingest(store, facts, facts[-1].id)
    kept = Nights.model_validate_json(store.meta(NIGHTS_META))
    (night,) = kept.nights
    assert (night.fell, night.woke, night.woke_at) == (EventId("11"), EventId("16"), WAKES)
    assert (night.said, night.timed) == ((EventId("12"),), (EventId("14"),))
    assert kept.when(PAID, EventId("13")) == "While I slept"

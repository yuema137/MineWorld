"""MA-3b C-b5: `mineworld run --cognition` with the real cognition process, a scripted model, record then replay.

Against the real binary and the shipped `--lockstep` entry (`lockstep_cognition.py` supplies only the model):

```text
(i)    record, then replay from the cassette: the same fact log and journal (A-4); decision logs equal apart from
       wall-time fields
(ii)   `mineworld replay` of the save reproduces it with no cognition process
(iii)  2 days, then 1 more, equals 3 days at once, with the memory home resumed, not rebuilt (A-8)
(iv)   Alice says something because a consult chose it: an accepted `talk` caused by her seat's request (A-5)
(v)    her memory home holds only facts she perceived (`mineworld perceived`)
(vi)   a world-day ceiling of 1 hands the seat back to `rule` at the same instant, the same way twice
(A-3)  a model 1 s slower per call and a child that stalls 2 s before reading leave the same history and decisions
```

No live model: `replies` is a pure function of the request. The runs are one to three simulated days of Market Town
with Alice on `lm` (the bundle's decision list), seed 7.
"""

from __future__ import annotations

import json
import sqlite3
import sys
import time
from dataclasses import dataclass
from pathlib import Path
from typing import Any, cast

import pytest
from binary import REPOSITORY, TIMEOUT_S, binary, mineworld

TESTS = Path(__file__).resolve().parent
MARKET = "worlds/market-town"
ALICE_LM = "packaging/decisions/market-town-alice-lm.yaml"
WALL_FIELDS = frozenset({"world_instance"})
"""What two decision logs of one history may differ in: the world instance, which every save allocates anew (§4.7).
Measured: a decision record holds no wall-time field, so nothing else is excluded."""


@dataclass
class Lane:
    """One run's directory: its save, its cognition store, configuration and cassette."""

    root: Path

    @property
    def save(self) -> Path:
        return self.root / "save"

    @property
    def store(self) -> Path:
        return self.root / "store"

    @property
    def cassette(self) -> Path:
        return self.root / "cassette.jsonl"

    def config(
        self,
        *,
        mode: str,
        cassette: Path | None = None,
        world_day_calls: int | None = None,
        shuffle_people: bool = False,
    ) -> Path:
        decisions = self.root / "seats.json"
        if not decisions.exists():
            decisions.write_text(
                mineworld("decisions", MARKET, "--decisions", ALICE_LM, "--json"), encoding="utf-8"
            )
        lines = [
            f"store = {json.dumps(str(self.store))}",
            f"decisions_json = {json.dumps(str(decisions))}",
            "[recording]",
            f'mode = "{mode}"',
            *([f"cassette = {json.dumps(str(cassette))}"] if cassette is not None else []),
            "[tiers]",
            'social = "local"',
            "[backends.local]",
            'kind = "openai-compatible"',
            'base_url = "http://127.0.0.1:9/v1"',
            'model = "replies"',
            'structured_output = "none"',
            # A scripted model costs nothing: the wall ceilings, which wait in lockstep, are set out of reach.
            "[budgets]",
            "calls_per_wall_hour = 1000000",
            "tokens_per_wall_day = 1000000000",
            *([f"calls_per_world_day = {world_day_calls}"] if world_day_calls else []),
            *(["[controller]", "shuffle_people = true"] if shuffle_people else []),
        ]
        path = self.root / f"cognition-{mode}.toml"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return path

    def run(self, days: int, config: Path, *entry: str, fails: bool = False) -> str:
        """`mineworld run … --cognition -- <python> lockstep_cognition.py [entry] --lockstep --config FILE`."""
        import subprocess

        command = [
            str(binary()),
            "run",
            MARKET,
            "--headless",
            "--seed",
            "7",
            "--days",
            str(days),
            "--save",
            str(self.save),
            "--decisions",
            ALICE_LM,
            "--cognition",
            "--",
            sys.executable,
            str(TESTS / "lockstep_cognition.py"),
            *entry,
            "--lockstep",
            "--config",
            str(config),
        ]
        started = time.monotonic()
        result = subprocess.run(
            command,
            cwd=REPOSITORY,
            capture_output=True,
            encoding="utf-8",
            timeout=TIMEOUT_S,
            check=False,
        )
        print(
            f"[lockstep] {days} day(s) in {time.monotonic() - started:.1f} s wall", file=sys.stderr
        )
        if fails:
            assert result.returncode != 0, "the run was to stop"
            return result.stderr
        if result.returncode != 0:
            raise RuntimeError(f"lockstep run exited {result.returncode}: {result.stderr[-4000:]}")
        return result.stdout

    def decisions(self) -> list[dict[str, Any]]:
        path = self.store / "alice.decisions.jsonl"
        lines = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line]
        return [line for line in lines if line.get("kind") == "decision"]


def history(save: Path) -> dict[str, list[tuple[Any, ...]]]:
    """The save's history as `scripts/ci_parity.py` compares it: the `facts`, `journal` and `sealed` tables."""
    connection = sqlite3.connect(save / "world.sqlite")
    try:
        return {
            table: connection.execute(f"SELECT * FROM {table} ORDER BY 1").fetchall()
            for table in ("facts", "journal", "sealed")
        }
    finally:
        connection.close()


def fingerprint(printed: str) -> str:
    return next(line for line in printed.splitlines() if line.startswith("history "))


def without_wall(value: object) -> object:
    """A decision record with its wall-time fields removed, recursively."""
    if isinstance(value, dict):
        items = cast(dict[str, object], value)
        return {key: without_wall(item) for key, item in items.items() if key not in WALL_FIELDS}
    if isinstance(value, list):
        return [without_wall(item) for item in cast(list[object], value)]
    return value


def home_marker(store: Path) -> str:
    (home,) = [path for path in store.glob("*/memory.sqlite")]
    connection = sqlite3.connect(home)
    try:
        return connection.execute("SELECT value FROM home_meta WHERE key = 'created'").fetchone()[0]
    finally:
        connection.close()


def home_facts(store: Path) -> set[int]:
    (home,) = [path for path in store.glob("*/memory.sqlite")]
    connection = sqlite3.connect(home)
    try:
        return {int(row[0]) for row in connection.execute("SELECT event_id FROM fact")}
    finally:
        connection.close()


@pytest.mark.real_binary
def test_record_then_replay_gives_the_same_history_and_the_save_replays_alone(
    tmp_path: Path,
) -> None:
    recorded, replayed = Lane(tmp_path / "record"), Lane(tmp_path / "replay")
    for lane in (recorded, replayed):
        lane.root.mkdir()
    # `--greet`: Alice greets an arrival, so (iv) does not rest on a resident happening to address her (ARC-392 moved
    # seed 7's lines away from her). The replay's cassette answers, so its model is not named.
    printed = recorded.run(
        2, recorded.config(mode="scripted"), "--record", str(recorded.cassette), "--greet"
    )
    assert "; alice: lm (lockstep cognition)" in printed
    again = replayed.run(2, replayed.config(mode="replay", cassette=recorded.cassette))
    assert fingerprint(printed) == fingerprint(again)
    assert history(recorded.save) == history(replayed.save), (
        "A-4: the same fact log, journal and sealed blocks"
    )
    assert [without_wall(d) for d in recorded.decisions()] == [
        without_wall(d) for d in replayed.decisions()
    ]

    # (iv) A-5: a talk Alice's consult chose was accepted, and its words are a `spoke` fact caused by her request.
    acted = [d for d in recorded.decisions() if d["record"]["outcome"] == "acted"]
    assert acted, "Alice acted on at least one consult"
    said = {event for decision in acted for event in decision.get("said", [])}
    facts = history(recorded.save)["facts"]
    accepted = [json.loads(row[-1]) for row in facts if str(row[0]) in said]
    spoke = [fact for fact in accepted if fact["event_type"] == "spoke"]
    assert spoke, "her words are a spoke fact"
    assert all(fact["caused_by"].get("action") for fact in spoke), "caused by her request"
    # A first line between strangers also leaves `became-acquainted`, a reaction to the `spoke` fact: every other fact
    # her accepted talk returned is caused by her request or by one of those facts.
    assert all(
        fact["caused_by"].get("action") or str(fact["caused_by"].get("event")) in said
        for fact in accepted
    ), "every fact her talk returned traces to her request"

    # (ii) The save replays with no cognition process at all.
    mineworld("replay", MARKET, "--save", str(recorded.save))

    # (v) Her memory home holds only what she perceived.
    perceived = {
        int(json.loads(line)["id"])
        for line in mineworld(
            "perceived", MARKET, "--save", str(recorded.save), "--person", "alice", "--json"
        ).splitlines()
    }
    assert home_facts(recorded.store) <= perceived

    # Triggers per seat-day (§4.8, Q-MA3a-2): consults per world day, measured.
    by_day: dict[int, int] = {}
    for decision in recorded.decisions():
        day = decision["input"]["observation"]["at"] // 86_400
        by_day[day] = by_day.get(day, 0) + 1
    print(f"[lockstep] consults per world day: {sorted(by_day.items())}", file=sys.stderr)


@pytest.mark.real_binary
def test_two_days_then_one_equals_three_with_the_home_resumed(tmp_path: Path) -> None:
    split, whole = Lane(tmp_path / "split"), Lane(tmp_path / "whole")
    for lane in (split, whole):
        lane.root.mkdir()
    split.run(2, split.config(mode="scripted"))
    marker = home_marker(split.store)
    resumed = split.run(3, split.config(mode="scripted"))
    assert "resumed" in resumed
    assert home_marker(split.store) == marker, "ARC-152: the home was resumed, not rebuilt"
    whole.run(3, whole.config(mode="scripted"))
    assert history(split.save) == history(whole.save), "A-8: 2 + 1 days is 3 days"
    assert [without_wall(d) for d in split.decisions()] == [
        without_wall(d) for d in whole.decisions()
    ]


@pytest.mark.real_binary
def test_a_slow_model_and_a_stalling_child_leave_the_same_history(tmp_path: Path) -> None:
    fast, slow = Lane(tmp_path / "fast"), Lane(tmp_path / "slow")
    for lane in (fast, slow):
        lane.root.mkdir()
    fast_out = fast.run(1, fast.config(mode="scripted"))
    slow_out = slow.run(1, slow.config(mode="scripted"), "--delay", "1", "--stall", "2")
    assert fast.decisions(), "a consult ran, so its latency could have mattered"
    assert fingerprint(fast_out) == fingerprint(slow_out)
    assert history(fast.save) == history(slow.save), "A-3: latency and stalls change no history"
    assert [without_wall(d) for d in fast.decisions()] == [
        without_wall(d) for d in slow.decisions()
    ]


@pytest.mark.real_binary
def test_a_world_day_ceiling_of_one_hands_back_to_rule_at_the_same_instant(tmp_path: Path) -> None:
    first, second = Lane(tmp_path / "first"), Lane(tmp_path / "second")
    for lane in (first, second):
        lane.root.mkdir()
    out = first.run(2, first.config(mode="scripted", world_day_calls=1))
    second.run(2, second.config(mode="scripted", world_day_calls=1))
    refused = [d for d in first.decisions() if d["record"]["outcome"] == "budget"]
    assert refused, "a second consult in a world day was refused"
    assert all("calls_per_world_day" in json.dumps(d["record"]) for d in refused)
    handbacks = next(line for line in out.splitlines() if line.startswith("lockstep "))
    assert " 0 handbacks" not in handbacks, handbacks
    assert history(first.save) == history(second.save), "deterministically"


@pytest.mark.real_binary
def test_a_model_that_fails_stops_the_run_and_the_resume_continues_the_same_history(
    tmp_path: Path,
) -> None:
    """Q-MA3b-2 and red team 751 R1: the model fails past its retries, the run stops naming it with a resumable
    save, and resuming with a working model gives exactly the history of a run that never stopped."""
    stopped, whole = Lane(tmp_path / "stopped"), Lane(tmp_path / "whole")
    for lane in (stopped, whole):
        lane.root.mkdir()
    said = stopped.run(2, stopped.config(mode="scripted"), "--fail-from", "5", fails=True)
    assert "the cognition process stopped the run (seat alice)" in said, said[-2000:]
    assert "ModelUnavailable" in said
    resumed = stopped.run(2, stopped.config(mode="scripted"))
    assert "resumed" in resumed
    whole.run(2, whole.config(mode="scripted"))
    assert history(stopped.save) == history(whole.save), "the resumed run is the uninterrupted one"
    assert [without_wall(d) for d in stopped.decisions()] == [
        without_wall(d) for d in whole.decisions()
    ]


def shown_people(cassette: Path) -> list[tuple[str, ...]]:
    """The `People here` list of every recorded request, in recording order, as the model was shown it."""
    from mineworld_cognition.record import Cassette

    shown: list[tuple[str, ...]] = []
    for entry in Cassette.load(cassette).entries:
        user = entry.request.messages[1].text if len(entry.request.messages) > 1 else ""
        line = next((row for row in user.splitlines() if row.startswith("People here: ")), None)
        if line is not None:
            shown.append(tuple(line.removeprefix("People here: ").split(", ")))
    return shown


@pytest.mark.real_binary
def test_shuffled_people_vary_across_consults_and_replay_identically(tmp_path: Path) -> None:
    """G-13 C3 (and red team 768 N2): under `--lockstep` with `[controller] shuffle_people = true`, the people shown
    to Alice change order between consults (so the switch reaches the lockstep seat, `consult_inputs.prepare`), and
    a replay from the run's cassette gives the same history and decisions."""
    recorded, replayed = Lane(tmp_path / "record"), Lane(tmp_path / "replay")
    for lane in (recorded, replayed):
        lane.root.mkdir()
    recorded.run(
        1,
        recorded.config(mode="scripted", shuffle_people=True),
        "--record",
        str(recorded.cassette),
    )
    shown = shown_people(recorded.cassette)
    by_group: dict[tuple[str, ...], set[tuple[str, ...]]] = {}
    for people in shown:
        if len(people) >= 2:
            by_group.setdefault(tuple(sorted(people)), set()).add(people)
    assert by_group, f"no consult showed two or more people: {shown}"
    assert any(len(orders) > 1 for orders in by_group.values()), (
        f"the same people were always shown in one order: {by_group}"
    )
    replayed.run(1, replayed.config(mode="replay", cassette=recorded.cassette, shuffle_people=True))
    assert history(recorded.save) == history(replayed.save), "the same history"
    assert [without_wall(d) for d in recorded.decisions()] == [
        without_wall(d) for d in replayed.decisions()
    ]

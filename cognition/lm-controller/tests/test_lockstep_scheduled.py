"""Scheduled acts on a lockstep `lm` seat through the real binary (`pr-scheduled-acts.md` §§4.3, 5 C4; D-SA-1).

A scratch copy of `worlds/social-cafe` enables `notices` and declares `rail`, which hana publishes and bob and carol
follow; hana is on `lm` (fallback `rule`) and her decision list schedules one notice. `mineworld run --cognition`
steps her through the shipped `--lockstep` entry with the scripted model of `lockstep_cognition.py`:

```text
record then replay   the post is made by her band at her first step at or after P — one notice-published caused
                     by her request, one `scheduled` record answered `accepted` — and a replay from the cassette
                     gives the same fact log, journal and decision log
a resume             a run stopped right after the posting step and resumed inside the window posts once, and
                     equals the uninterrupted run (her band rebuilds what it submitted from its log)
```
"""

from __future__ import annotations

import json
import shutil
import sqlite3
import subprocess
import sys
from pathlib import Path
from typing import Any

import pytest
from binary import REPOSITORY, TIMEOUT_S, binary, mineworld

TESTS = Path(__file__).resolve().parent
NOTICES = """\
topics:
  rail:
    body: text
    publishers: [hana]
    valid_for: { min: "1h", max: "7d" }
    per_day: 4
"""
FOLLOWS = "notices: { subscribe: [rail] }\n"
TEXT = "The 08:10 to the coast is cancelled."
HANA_FIRST = 25_207
"""Hana's first step: the world begins at day 0 07:00 (25 200 s) and she is seat 7."""


def _replaced_once(text: str, old: str, new: str) -> str:
    assert text.count(old) == 1, f"exactly one {old!r}"
    return text.replace(old, new, 1)


def _town(root: Path, day: int, at: str) -> tuple[Path, Path]:
    """The scratch world and its decision list: hana on `lm`, scheduled to post on `rail` at `day` `at`."""
    world = root / "social-cafe"
    shutil.copytree(REPOSITORY / "worlds" / "social-cafe", world)
    manifest = world / "world.yaml"
    text = _replaced_once(
        manifest.read_text(encoding="utf-8"), "  - appearance\n", "  - appearance\n  - notices\n"
    )
    if "\nconfigure:\n" in text:
        text = _replaced_once(text, "\nconfigure:\n", "\nconfigure:\n  - notices\n")
    else:
        text += "\nconfigure:\n  - notices\n"
    manifest.write_text(text, encoding="utf-8")
    (world / "configure").mkdir(exist_ok=True)
    (world / "configure" / "notices.yaml").write_text(NOTICES, encoding="utf-8")
    for person in ("bob", "carol"):
        path = world / "people" / f"{person}.yaml"
        path.write_text(path.read_text(encoding="utf-8") + FOLLOWS, encoding="utf-8")
    decisions = root / "decisions.yaml"
    decisions.write_text(
        "models:\n  lm: { fallback: rule }\nassign:\n  - { seat: hana, model: lm }\n"
        "scheduled:\n  - seat: hana\n    acts:\n"
        f'      - {{ day: {day}, at: "{at}", act: publish-notice, topic: rail, text: "{TEXT}", '
        "valid_for_minutes: 240 }\n",
        encoding="utf-8",
    )
    return world, decisions


class Lane:
    """One run's directory: its save, its cognition store, configuration and cassette."""

    def __init__(self, root: Path, world: Path, decisions: Path) -> None:
        root.mkdir()
        self.root, self.world, self.list = root, world, decisions
        self.save, self.store, self.cassette = (
            root / "save",
            root / "store",
            root / "cassette.jsonl",
        )

    def config(self, mode: str, cassette: Path | None = None) -> Path:
        seats = self.root / "seats.json"
        if not seats.exists():
            seats.write_text(
                mineworld("decisions", self.world, "--decisions", self.list, "--json"),
                encoding="utf-8",
            )
        lines = [
            f"store = {json.dumps(str(self.store))}",
            f"decisions_json = {json.dumps(str(seats))}",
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
            "[budgets]",
            "calls_per_wall_hour = 1000000",
            "tokens_per_wall_day = 1000000000",
        ]
        path = self.root / f"cognition-{mode}.toml"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return path

    def run(self, days: int, config: Path, *entry: str) -> str:
        command = [
            str(binary()),
            "run",
            str(self.world),
            "--headless",
            "--seed",
            "7",
            "--days",
            str(days),
            "--save",
            str(self.save),
            "--decisions",
            str(self.list),
            "--cognition",
            "--",
            sys.executable,
            str(TESTS / "lockstep_cognition.py"),
            *entry,
            "--lockstep",
            "--config",
            str(config),
        ]
        result = subprocess.run(
            command,
            cwd=REPOSITORY,
            capture_output=True,
            encoding="utf-8",
            timeout=TIMEOUT_S,
            check=False,
        )
        if result.returncode != 0:
            raise RuntimeError(f"lockstep run exited {result.returncode}: {result.stderr[-4000:]}")
        return result.stdout

    def log(self, kind: str) -> list[dict[str, Any]]:
        path = self.store / "hana.decisions.jsonl"
        lines = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line]
        return [line for line in lines if line.get("kind") == kind]

    def notices(self) -> list[dict[str, Any]]:
        """The save's `notice-published` facts."""
        facts = _history(self.save)["facts"]
        decoded = [json.loads(row[-1]) for row in facts]
        return [fact for fact in decoded if fact["event_type"] == "notice-published"]


def _history(save: Path) -> dict[str, list[tuple[Any, ...]]]:
    connection = sqlite3.connect(save / "world.sqlite")
    try:
        return {
            table: connection.execute(f"SELECT * FROM {table} ORDER BY 1").fetchall()
            for table in ("facts", "journal", "sealed")
        }
    finally:
        connection.close()


def _without_instance(records: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [{k: v for k, v in record.items() if k != "world_instance"} for record in records]


@pytest.mark.real_binary
def test_a_scheduled_post_on_a_lockstep_seat_records_and_replays(tmp_path: Path) -> None:
    world, decisions = _town(tmp_path, 0, "09:00")
    recorded = Lane(tmp_path / "record", world, decisions)
    replayed = Lane(tmp_path / "replay", world, decisions)
    printed = recorded.run(1, recorded.config("scripted"), "--record", str(recorded.cassette))
    assert "; hana: lm (lockstep cognition)" in printed, printed
    (posted,) = recorded.notices()
    assert posted["at"] == HANA_FIRST + 7_200, "her first step at or after 09:00 (32 400)"
    assert posted["caused_by"].get("action"), "caused by her request"
    (record,) = recorded.log("scheduled")
    assert (record["answer"], record["at"], record["instant"]) == ("accepted", posted["at"], 32_400)

    replayed.run(1, replayed.config("replay", cassette=recorded.cassette))
    assert _history(recorded.save) == _history(replayed.save), "the same fact log and journal"
    for kind in ("decision", "scheduled"):
        assert _without_instance(recorded.log(kind)) == _without_instance(replayed.log(kind)), kind


@pytest.mark.real_binary
def test_a_resumed_lockstep_run_posts_once(tmp_path: Path) -> None:
    """P = day 1 06:45 (110 700), its window to 114 300; `--days 1` ends at day 1 07:00, after her posting step at
    110 707. The resumed run steps her inside the window: her log says the act was submitted, so nothing is sent."""
    world, decisions = _town(tmp_path, 1, "06:45")
    split = Lane(tmp_path / "split", world, decisions)
    whole = Lane(tmp_path / "whole", world, decisions)
    split.run(1, split.config("scripted"))
    assert len(split.notices()) == 1
    resumed = split.run(2, split.config("scripted"))
    assert "resumed" in resumed
    whole.run(2, whole.config("scripted"))
    assert len(split.notices()) == 1, "posted once across the resume"
    assert len(split.log("scheduled")) == 1
    assert _history(split.save) == _history(whole.save), "the resumed run is the uninterrupted one"

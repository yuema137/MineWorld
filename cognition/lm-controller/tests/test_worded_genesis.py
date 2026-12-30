"""FR-1 B5 on the real binary: a rule in force at genesis, as an employee on `lm` remembers it.

`mineworld run --cognition` (`lockstep_cognition.py` supplies a scripted model) on a copy of Market Town that enacts a
lateness fine at genesis and posts employers' terms on a topic. Alice's first step carries her job and
the notice; her memory home must hold them with the café's name and the real amounts. Absorbed before the step's
observation is learned from, they were "somewhere" and "an amount" for ever (`_reviews/861-20261222.md`).
"""

from __future__ import annotations

import json
import re
import shutil
import sqlite3
import subprocess
import sys
from pathlib import Path

import pytest
from binary import REPOSITORY, TIMEOUT_S, binary, mineworld

TESTS = Path(__file__).resolve().parent
DECISIONS = """models:
  lm: { fallback: rule }
assign:
  - { seat: alice, model: lm }
memory:
  default: { policy: keep-all }
"""
"""Alice on `lm`; `keep-all`, so the pass at the day's end leaves the first step's lines to read."""
CONFIGURED = {
    "governance": """provisions:
  lateness-fines:
    title: Fines for lateness
    in_force: true
    electorate: { tag: resident }
    quorum: 1
    pass_permille: 501
    voting_minutes: 60
""",
    "employment": """parameters:
  - { deduction_enabled: false, announce_topic: staff.rules }
  - { while: lateness-fines, deduction_enabled: true, per_late_minute: 5, cap_per_shift: 300 }
""",
    "notices": """topics:
  staff.rules:
    body: text
    publishers: []
    valid_for: { min: "1h", max: "48h" }
    per_day: 4
defaults:
  by_tag: { resident: [staff.rules] }
""",
}


def _replaced(path: Path, old: str, new: str) -> None:
    text = path.read_text(encoding="utf-8")
    assert old in text, f"{path} no longer holds {old!r}"
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def _fined_town(root: Path) -> Path:
    world = root / "market-town"  # a World Pack's id is its directory's name
    shutil.copytree(REPOSITORY / "worlds" / "market-town", world)
    _replaced(world / "world.yaml", "  - home\n\n", "  - home\n  - governance\n  - notices\n\n")
    _replaced(
        world / "world.yaml",
        "  - needs\n\n",
        "  - needs\n  - governance\n  - notices\n  - employment\n\n",
    )
    for pack, text in CONFIGURED.items():
        (world / "configure" / f"{pack}.yaml").write_text(text, encoding="utf-8")
    _replaced(world / "people" / "alice.yaml", "\ntags:\n", "\ntags:\n  - resident\n")
    return world


@pytest.mark.real_binary
def test_a_rule_in_force_at_genesis_is_remembered_with_its_amounts_and_place(
    tmp_path: Path,
) -> None:
    world = _fined_town(tmp_path)
    decisions = tmp_path / "decisions.yaml"
    decisions.write_text(DECISIONS, encoding="utf-8")
    seats = tmp_path / "seats.json"
    listed = mineworld("decisions", str(world), "--decisions", str(decisions), "--json")
    seats.write_text(listed, encoding="utf-8")
    config = tmp_path / "cognition.toml"
    config.write_text(
        f"store = {json.dumps(str(tmp_path / 'store'))}\ndecisions_json = {json.dumps(str(seats))}\n"
        '[recording]\nmode = "scripted"\n[tiers]\nsocial = "local"\n[backends.local]\n'
        'kind = "openai-compatible"\nbase_url = "http://127.0.0.1:9/v1"\nmodel = "replies"\n'
        'structured_output = "none"\n'
        # A wall ceiling waits in lockstep; a scripted model costs nothing, so they are out of reach.
        "[budgets]\ncalls_per_wall_hour = 1000000\ntokens_per_wall_day = 1000000000\n",
        encoding="utf-8",
    )
    command = [str(binary()), "run", str(world), "--headless", "--seed", "7", "--days", "1"]
    command += [
        "--save",
        str(tmp_path / "save"),
        "--decisions",
        str(decisions),
        "--cognition",
        "--",
    ]
    command += [sys.executable, str(TESTS / "lockstep_cognition.py"), "--lockstep"]
    command += ["--config", str(config)]
    ran = subprocess.run(
        command,
        cwd=REPOSITORY,
        capture_output=True,
        encoding="utf-8",
        timeout=TIMEOUT_S,
        check=False,
    )
    assert ran.returncode == 0, ran.stderr[-4000:]

    (home,) = (tmp_path / "store").glob("*/memory.sqlite")
    connection = sqlite3.connect(home)
    try:
        rows: list[tuple[str, str]] = connection.execute(
            "SELECT fact.kind, access.gist FROM access JOIN fact USING (event_key) WHERE fact.at = "
            "(SELECT min(at) FROM fact) AND fact.kind IN ('hired', 'notice-published')"
        ).fetchall()
        traded: list[tuple[str, str]] = connection.execute(
            "SELECT fact.kind, access.gist FROM access JOIN fact USING (event_key) WHERE fact.kind IN "
            "('sold', 'items-transferred')"
        ).fetchall()
        # Each sale she sees is two facts, the sale and its payment, and one line of hers (#941).
        paid: list[tuple[str]] = connection.execute(
            "SELECT access.salience FROM access JOIN fact USING (event_key) WHERE fact.kind = 'money-transferred' "
            "AND fact.at IN (SELECT at FROM fact WHERE kind = 'sold')"
        ).fetchall()
    finally:
        connection.close()
    assert sorted(rows) == [
        ("hired", "I was hired to work at The Daily Bean."),
        (
            "notice-published",
            'Posted on staff.rules: My employer\'s rule: while "Fines for lateness" is in force, a shift '
            "started late or missed costs $0.05 for each started minute, at most $3.00 a shift.",
        ),
    ]
    # What she sees sold in the café over the day: who bought what, for how much and where, never "an item for 267".
    sales = [gist for kind, gist in traded if kind == "sold"]
    assert sales, "somebody buys something where she works"
    for gist in sales:
        assert re.fullmatch(r".+ bought .+ for \$\d+\.\d\d at The Daily Bean\.", gist), gist
    for _, gist in traded:
        assert "an item" not in gist and "items-transferred" not in gist, gist
    assert paid == [("ambient",)] * len(sales)

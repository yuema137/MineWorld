"""Records `fixtures/recorded_facts.json`: one real fact of each kind that this package reads by its payload.

`test_recorded_facts.py` runs every reader on them. Record them again when a pack changes a payload or a reader learns a
new kind, from the repository root, after `cargo build -p mineworld-cli`:

    uv run --locked python cognition/lm-controller/tests/record_facts.py

It runs Market Town for three days with no model, which takes a few minutes, and needs no key. The town is changed so
that each kind occurs: a rule on lateness is posted at the start and repealed on the first day, workers leave for work
as their shift begins, and Grace, who is moved by this script (`--sell`), puts something of hers up for sale, changes
its price and withdraws it. The third day is a Saturday, when the market changes the store's prices.
"""

from __future__ import annotations

import json
import shutil
import sys
import tempfile
from pathlib import Path
from typing import Any

from binary import REPOSITORY, mineworld

FIXTURE = Path(__file__).parent / "fixtures" / "recorded_facts.json"
SEATS = ("grace", "felix", "alice", "bob", "visitor")
"""Whose facts are read. Grace sells; Felix works in the store and is late."""
OF_READERS = frozenset(
    {"spoke", "arrived", "person-entered-place", "late-for-shift", "items-transferred"}
)
"""The kinds read outside the two tables of readers: triggers, the report's lines, and its offers kept."""

# `base: 0`: nobody is for the rule, so all vote for its repeal.
DECISIONS = """models:
  rule:
    parameters:
      commute: { mode: at-boundary }
      governance: { stances: [ { provision: lateness-fines, base: 0, per_own_lateness: 0 } ] }
  lm: { fallback: rule }
default: rule
assign:
  - { seat: grace, model: lm }
"""
CONFIGURED = {
    "governance": """provisions:
  lateness-fines:
    title: Fines for lateness
    in_force: true
    electorate: { tag: resident }
    quorum: 1
    pass_permille: 501
    voting_minutes: 60
ballots:
  - { provision: lateness-fines, change: repeal, day: 0, at: "10:00" }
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


def kinds() -> frozenset[str]:
    """Every kind of fact that this package reads by its payload."""
    from mineworld_cognition.inspect.claims.owned import World
    from mineworld_cognition.memory.render import RENDERERS

    return OF_READERS | RENDERERS.keys() | World.TAKES.keys()


def _replaced(path: Path, old: str, new: str) -> None:
    text = path.read_text(encoding="utf-8")
    assert old in text, f"{path} no longer holds {old!r}"
    path.write_text(text.replace(old, new, 1), encoding="utf-8")


def _town(root: Path) -> Path:
    world = root / "market-town"  # a World Pack's id is its directory's name
    shutil.copytree(REPOSITORY / "worlds" / "market-town", world)
    listed = world / "world.yaml"
    _replaced(listed, "  - home\n\n", "  - home\n  - governance\n  - notices\n\n")
    _replaced(listed, "  - needs\n\n", "  - needs\n  - governance\n  - notices\n  - employment\n\n")
    for pack, text in CONFIGURED.items():
        (world / "configure" / f"{pack}.yaml").write_text(text, encoding="utf-8")
    for person in (world / "people").glob("*.yaml"):
        if person.stem not in ("visitor", "wanderer"):
            _replaced(person, "\ntags:\n", "\ntags:\n  - resident\n")
    return world


def _facts(world: Path, save: Path, person: str) -> list[dict[str, Any]]:
    printed = mineworld("perceived", world, "--save", save, "--person", person, "--json")
    return [json.loads(line) for line in printed.splitlines() if line]


def _identity(world: Path, person: str, facts: list[dict[str, Any]]) -> str:
    """Who `person` is in the run: the bearer of the name that their file gives."""
    lines = (world / "people" / f"{person}.yaml").read_text(encoding="utf-8").splitlines()
    name = next(line.removeprefix("name: ") for line in lines if line.startswith("name: "))
    named = (f["payload"]["payload"] for f in facts if f["event_type"] == "named")
    return next(body["person"]["entity"] for body in named if body["name"] == name)


def record(root: Path) -> dict[str, Any]:
    """The first fact of each kind, for the person of `SEATS` it is about, else for whoever perceived it first."""
    world, save, decisions = _town(root), root / "save", root / "decisions.yaml"
    decisions.write_text(DECISIONS, encoding="utf-8")
    mineworld(
        "run", world, "--headless", "--seed", "7", "--days", "3", "--save", save,
        "--decisions", decisions, "--cognition", "--", sys.executable, Path(__file__), "--sell",
    )  # fmt: skip
    first: dict[str, tuple[bool, int, dict[str, Any]]] = {}
    for person in SEATS:
        facts = _facts(world, save, person)
        me = _identity(world, person, facts)
        for fact in facts:
            kind = fact["event_type"]
            rank = (me not in fact["participants"], int(fact["id"]))
            if kind in kinds() and (kind not in first or rank < first[kind][:2]):
                first[kind] = (*rank, {"me": me, "fact": fact})
    return {kind: first[kind][2] for kind in sorted(first)}


def sell() -> None:
    """Grace's half of the run, over standard input and output (`docs/PROTOCOL.md`'s lockstep): three requests at
    the first steps, and nothing after."""

    def send(frame: dict[str, Any]) -> None:
        sys.stdout.write(json.dumps(frame, separators=(",", ":")) + "\n")
        sys.stdout.flush()

    hello = json.loads(sys.stdin.readline())
    seats = [seat["seat"] for seat in hello["seats"]]
    send({"t": "ready", "version": hello["version"], "cursors": dict.fromkeys(seats)})
    asked: list[tuple[str, dict[str, int]]] = [
        ("list-for-sale", {"price": 120}),
        ("set-price", {"price": 150}),
        ("withdraw", {}),
    ]
    while (frame := json.loads(sys.stdin.readline()))["t"] != "bye":
        if asked:
            action, payload = asked.pop(0)
            observation = frame["observation"]
            item = next(
                offer["payload"]["item"]
                for offer in observation["affordances"]
                if offer["action_type"] == "put-down"
            )
            request = {
                "actor": observation["observer"],
                "action_type": action,
                "target": None,
                "payload": {"action_type": action, "payload": {"item": item, **payload}},
                "actor_location": None,
            }
            send({"t": "submit", "seat": frame["seat"], "request": request})
            answer = json.loads(sys.stdin.readline())
            assert "accepted" in json.dumps(answer).lower(), answer
        send({"t": "done", "seat": frame["seat"], "handback": None})


def main() -> None:
    if "--sell" in sys.argv:
        sell()
        return
    with tempfile.TemporaryDirectory() as scratch:
        found = record(Path(scratch))
    missing = sorted(kinds() - found.keys())
    assert not missing, f"the run held no fact of {missing}: the fixture is left as it was"
    FIXTURE.parent.mkdir(exist_ok=True)
    text = json.dumps(found, indent=1, ensure_ascii=False, sort_keys=True)
    FIXTURE.write_text(text + "\n", encoding="utf-8", newline="\n")
    print(f"{len(found)} facts in {FIXTURE.name}")


if __name__ == "__main__":
    main()

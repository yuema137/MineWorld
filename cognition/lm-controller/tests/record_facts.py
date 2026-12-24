"""Records `fixtures/recorded_facts.json`: one real fact of each kind that this package reads by its payload, and a
second one of the kinds in `SECOND`, whose payload has another form too.

`test_recorded_facts.py` runs every reader on them, and records again to compare the shapes. Record them again when a pack changes a payload or a reader learns a
new kind, from the repository root, after `cargo build -p mineworld-cli`:

    uv run --locked python cognition/lm-controller/tests/record_facts.py

It runs Market Town for three days with no model, which takes about ten seconds, and needs no key. The town is changed
so that each kind occurs: a rule on lateness is posted at the start and repealed on the first day, workers leave for
work as their shift begins, Bob has a job under Ivan that he never goes to, and Grace, who is moved by this script
(`--grace`), puts something of hers up for sale, changes its price, withdraws it, and takes leave of whoever talks to
her first. The third day is a Saturday, when the market changes the store's prices.
"""

from __future__ import annotations

import json
import shutil
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path
from typing import Any

from binary import REPOSITORY, mineworld

FIXTURE = Path(__file__).parent / "fixtures" / "recorded_facts.json"
SEATS = ("grace", "felix", "alice", "bob", "visitor")
"""Whose facts are read. Grace sells and takes leave; Felix works in the store and is late; Bob stays away."""
OF_READERS = frozenset(
    {"spoke", "arrived", "person-entered-place", "late-for-shift", "items-transferred"}
)
"""The kinds read outside the two tables of readers: triggers, the report's lines, and its offers kept."""
SECOND: dict[str, tuple[str, Callable[[dict[str, Any]], bool]]] = {
    "conversation-ended, farewell": (
        "conversation-ended",
        lambda body: isinstance(body["how"], dict) and "farewell" in body["how"],
    ),
    "late-for-shift, absent": (
        "late-for-shift",
        lambda body: body["absent"] and body["level"] == "warning" and "manager" in body,
    ),
}
"""The second facts, by their names in the fixture: the kind, and which of its payloads are of that form."""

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
# His routine has him at the station then.
BOBS_JOB = """
job:
  employer: station-news
  workplace: workplace
  from: "12:00"
  until: "13:00"
  wage: 1775
"""


def kinds() -> frozenset[str]:
    """Every kind of fact that this package reads by its payload."""
    from mineworld_cognition.inspect.claims.owned import World
    from mineworld_cognition.memory.render import RENDERERS

    return OF_READERS | RENDERERS.keys() | World.TAKES.keys()


def _name(fact: dict[str, Any]) -> str:
    """What `fact` is called in the fixture: a name of `SECOND`, else its kind."""
    kind, body = fact["event_type"], fact["payload"]["payload"]
    return next((name for name, (of, such) in SECOND.items() if of == kind and such(body)), kind)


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
    _replaced(world / "people" / "ivan.yaml", "\njob:\n", "\njob:\n  manages: true\n")
    _replaced(world / "people" / "bob.yaml", "\ntags:\n", BOBS_JOB + "\ntags:\n")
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
    """The first fact of each name (`_name`), for the person of `SEATS` it is about, else for whoever perceived it first."""
    world, save, decisions = _town(root), root / "save", root / "decisions.yaml"
    decisions.write_text(DECISIONS, encoding="utf-8")
    mineworld(
        "run", world, "--headless", "--seed", "7", "--days", "3", "--save", save,
        "--decisions", decisions, "--cognition", "--", sys.executable, Path(__file__), "--grace",
    )  # fmt: skip
    first: dict[str, tuple[bool, int, dict[str, Any]]] = {}
    for person in SEATS:
        facts = _facts(world, save, person)
        me = _identity(world, person, facts)
        for fact in facts:
            if fact["event_type"] not in kinds():
                continue
            name = _name(fact)
            rank = (me not in fact["participants"], int(fact["id"]))
            if name not in first or rank < first[name][:2]:
                first[name] = (*rank, {"me": me, "fact": fact})
    return {name: first[name][2] for name in sorted(first)}


def grace() -> None:
    """Grace's half of the run, over standard input and output (`docs/PROTOCOL.md`'s lockstep): three requests at
    the first steps, a leave from the first conversation after them, and nothing more."""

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
    left = False
    while (frame := json.loads(sys.stdin.readline()))["t"] != "bye":
        observation = frame["observation"]
        offers = {offer["action_type"]: offer for offer in reversed(observation["affordances"])}
        if asked or (not left and "end-conversation" in offers):
            if asked:
                action, payload = asked.pop(0)
                target, body = None, {"item": offers["put-down"]["payload"]["item"], **payload}
            else:
                action, left = "end-conversation", True
                target, body = offers[action]["target"], {"utterance": None}
            request = {
                "actor": observation["observer"],
                "action_type": action,
                "target": target,
                "payload": {"action_type": action, "payload": body},
                "actor_location": None,
            }
            send({"t": "submit", "seat": frame["seat"], "request": request})
            answer = json.loads(sys.stdin.readline())
            assert "accepted" in json.dumps(answer).lower(), answer
        send({"t": "done", "seat": frame["seat"], "handback": None})


def main() -> None:
    if "--grace" in sys.argv:
        grace()
        return
    with tempfile.TemporaryDirectory() as scratch:
        found = record(Path(scratch))
    missing = sorted((kinds() | SECOND.keys()) - found.keys())
    assert not missing, f"the run held no fact of {missing}: the fixture is left as it was"
    FIXTURE.parent.mkdir(exist_ok=True)
    text = json.dumps(found, indent=1, ensure_ascii=False, sort_keys=True)
    FIXTURE.write_text(text + "\n", encoding="utf-8", newline="\n")
    print(f"{len(found)} facts in {FIXTURE.name}")


if __name__ == "__main__":
    main()

"""LDL's integration checkpoint: six LM people of Market Town live two normal days under `mineworld run --cognition`
with a scripted daily-life model (`pr-lm-daily-life.md` §8 C3, acceptance A-4: the real binary, the shipped
`--lockstep` entry, no LLM).

The model (`lockstep_daily.py`) reads nothing but the prompt. So a pass says the prompt and the triggers give an LM
what it needs to sleep at home, eat and keep a routine, and that the world accepts those acts; it says nothing about
what a real model does (that is the Gate's, §9). The day is judged by the experiments' pre-registered normal-life
check, `daylife.py`, read from its repository path with the SHA-256 the design froze (Q-LDL-7), never a copy:

```text
verdict     daylife.py --days 2 --lm-speakers <the six>: valid
flags       no LM person-day carries sleep_low, no_meal or still (the flags G-24 and G-25 own)
LM sleep    every LM fell-asleep follows an LM-choice sleep or sleep-until of that seat (outcome acted, I-LDL-5)
fallbacks   0 for every outcome (fell_back, budget, disconnected), and 0 handbacks
rhythm      rhythm consults per seat-day within 24, reached within the accepted go's; none while asleep, and no
            withdrawn kind (part, night, meal, idle) anywhere (r4)
```
"""

from __future__ import annotations

import hashlib
import json
import subprocess
import sys
import time
from collections import Counter
from pathlib import Path
from typing import Any

import pytest
from binary import REPOSITORY, TIMEOUT_S, binary, mineworld

TESTS = Path(__file__).resolve().parent
MARKET = "worlds/market-town"
SEATS = ("alice", "bob", "carol", "erin", "felix", "ivan")
DAYS = 2
DAILY = ("rhythm", "reached", "agenda")
WITHDRAWN = ("part", "night", "meal", "idle")
"""r2's trigger kinds, withdrawn by the operator's rulings of 2026-12-13: none may appear in a log."""
SCRIPTS = REPOSITORY / ".structured-coding/plans/research-use/evidence/experiments-2/scripts"
FROZEN = {
    "daylife.py": "365b0c2d6e52a18e5bfea75f4d10b7118307201886af1d82e64bd0ecd50b840c",
    "extract.py": "1f401272ed066700b976c5095393e62feb8f08a8720264d05aa0cc412ad43656",
}
"""The pre-registered check's SHA-256 at `3d7157652` (design, Binding parents)."""
OWNED = {"sleep_low", "no_meal", "still"}
"""The flags G-24 and G-25 own; the others are reported, not asserted (§8 C3, item 7)."""
CEILING = {"rhythm": 24, "agenda": 4}
"""The rhythm's per-seat-day ceiling: 1 440 / 60 consults if never consulted otherwise and never asleep; `reached` is
bounded by the seat's accepted `go`s instead."""
DECISIONS = "models:\n  lm: { fallback: rule }\nassign:\n" + "".join(
    f"  - {{ seat: {seat}, model: lm }}\n" for seat in SEATS
)


def _scripts() -> dict[str, Path]:
    found: dict[str, Path] = {}
    for name, digest in FROZEN.items():
        path = SCRIPTS / name
        if not path.is_file():
            pytest.fail(
                f"{path} is missing: the pre-registered check (#770) must be on this base; never vendored"
            )
        actual = hashlib.sha256(path.read_bytes()).hexdigest()
        assert actual == digest, (
            f"{name}: SHA-256 {actual}, frozen {digest}; the pre-registration owns it"
        )
        found[name] = path
    return found


def _config(root: Path, *, daily_life: bool = True, think: int = 60) -> Path:
    decisions = root / "decisions.yaml"
    decisions.write_text(DECISIONS, encoding="utf-8")
    seats = root / "seats.json"
    seats.write_text(
        mineworld("decisions", MARKET, "--decisions", decisions, "--json"), encoding="utf-8"
    )
    lines = [
        f"store = {json.dumps(str(root / 'store'))}",
        f"decisions_json = {json.dumps(str(seats))}",
        "[recording]",
        'mode = "scripted"',
        "[tiers]",
        'social = "local"',
        "[backends.local]",
        'kind = "openai-compatible"',
        'base_url = "http://127.0.0.1:9/v1"',
        'model = "daily"',
        'structured_output = "none"',
        "[budgets]",
        "calls_per_wall_hour = 1000000",
        "tokens_per_wall_day = 1000000000",
        "[controller]",
        f"daily_life = {'true' if daily_life else 'false'}",
        # LDL's own arm, pre-registered with r4's rhythm; off by default since MT-2 (ARC-398).
        f"think_every_minutes = {think}",
    ]
    path = root / "cognition.toml"
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return path


def _run(root: Path, config: Path) -> None:
    command = [
        str(binary()),
        "run",
        MARKET,
        "--headless",
        "--seed",
        "7",
        "--days",
        str(DAYS),
        "--save",
        str(root / "save"),
        "--decisions",
        str(root / "decisions.yaml"),
        "--cognition",
        "--",
        sys.executable,
        str(TESTS / "lockstep_daily.py"),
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
    print(f"[daily] {DAYS} days in {time.monotonic() - started:.1f} s wall", file=sys.stderr)
    if result.returncode != 0:
        raise RuntimeError(f"lockstep run exited {result.returncode}: {result.stderr[-4000:]}")


def _log(root: Path, seat: str) -> list[dict[str, Any]]:
    path = root / "store" / f"{seat}.decisions.jsonl"
    rotated = sorted(path.parent.glob(f"{path.name}.*"), key=lambda p: -int(p.suffix[1:]))
    return [
        json.loads(line)
        for part in (*rotated, path)
        for line in part.read_text(encoding="utf-8").splitlines()
        if line
    ]


def _people() -> list[str]:
    for line in mineworld("validate", MARKET).splitlines():
        words = line.split()
        if words and words[0] == "people":
            return [word.strip(",") for word in words[1:]]
    raise AssertionError("mineworld validate lists no people")


def _facts(root: Path) -> list[dict[str, Any]]:
    """The union of every person's perceived stream (as the experiments' `explore.sh` builds it)."""
    union = root / "all.jsonl"
    with union.open("w", encoding="utf-8") as out:
        for person in _people():
            out.write(
                mineworld(
                    "perceived", MARKET, "--save", root / "save", "--person", person, "--json"
                )
            )
    seen: dict[str, dict[str, Any]] = {}
    for line in union.read_text(encoding="utf-8").splitlines():
        if line:
            fact = json.loads(line)
            seen[fact["id"]] = fact
    return list(seen.values())


def daylife(
    root: Path, scripts: dict[str, Path], lm: list[str]
) -> tuple[list[str], list[list[str]]]:
    """`extract.py` then `daylife.py`, as the experiments run them: the summary row and the per-person-day rows."""
    _facts(root)
    for script, arguments in (
        ("extract.py", [str(root / "all.jsonl"), str(root)]),
        (
            "daylife.py",
            [
                "--days",
                str(DAYS),
                "--lm-speakers",
                ",".join(lm),
                "--rows",
                str(root / "rows.tsv"),
                f"LDL={root / 'facts.tsv.gz'}",
            ],
        ),
    ):
        done = subprocess.run(
            [sys.executable, "-I", str(scripts[script]), *arguments],
            capture_output=True,
            encoding="utf-8",
            timeout=TIMEOUT_S,
            check=True,
        )
        if script == "daylife.py":
            (root / "daylife.tsv").write_text(done.stdout, encoding="utf-8")
    summary = (root / "daylife.tsv").read_text(encoding="utf-8").splitlines()[1].split("\t")
    rows = [
        line.split("\t")
        for line in (root / "rows.tsv").read_text(encoding="utf-8").splitlines()[1:]
    ]
    return summary, rows


def observers(root: Path) -> dict[str, str]:
    """Each seat's person, as its own consults observed it."""
    found: dict[str, str] = {}
    for seat in SEATS:
        decision = next(line for line in _log(root, seat) if line.get("kind") == "decision")
        found[seat] = str(decision["input"]["observation"]["observer"])
    return found


def lm_sleeps(logs: dict[str, list[dict[str, Any]]]) -> list[int]:
    """The instants a seat's own LM-choice consults had the world accept `sleep` or `sleep-until` (I-LDL-5): outcome
    `acted` only, so a sleep `rule` decided after a `fell_back`, `budget` or `disconnected` consult never counts."""
    return [
        line["input"]["observation"]["at"]
        for lines in logs.values()
        for line in lines
        if line.get("kind") == "decision"
        and line["record"]["outcome"] == "acted"
        and acted(line) in ("sleep", "sleep-until")
    ]


def acted(line: dict[str, Any]) -> str | None:
    """The action type a decision's consult submitted, or `None`."""
    request: dict[str, Any] | None = line["record"].get("request")
    return None if request is None else str(request.get("action_type"))


SAME_STEP_S = 30
"""`run`'s stride: a seat's accepted act and the fact it causes fall in one step."""


def unexplained_sleeps(
    facts: list[dict[str, Any]], slept: dict[str, list[int]]
) -> list[tuple[str, int]]:
    """Each LM person's `fell-asleep` that no LM-choice sleep of their own seat began, as (person, at)."""
    found: list[tuple[str, int]] = []
    for fact in facts:
        if fact["event_type"] != "fell-asleep":
            continue
        person = str(fact["payload"]["payload"]["person"]["entity"])
        if person in slept and not any(0 <= fact["at"] - at <= SAME_STEP_S for at in slept[person]):
            found.append((person, fact["at"]))
    return found


def check_day(root: Path, scripts: dict[str, Path]) -> dict[str, Any]:
    """Every A-4 measurement of one run; the test asserts on it, the counterfactuals only record it."""
    people = observers(root)
    summary, rows = daylife(root, scripts, sorted(people.values(), key=int))
    flags = Counter(flag for row in rows for flag in row[-1].split(",") if flag != "-")
    facts = _facts(root)
    slept = {person: lm_sleeps({seat: _log(root, seat)}) for seat, person in people.items()}
    unexplained = unexplained_sleeps(facts, slept)
    outcomes: Counter[str] = Counter()
    kinds: dict[str, Counter[str]] = {}
    asleep_or_walking: list[tuple[str, str, int]] = []
    accepted_goes: Counter[str] = Counter()
    for seat in SEATS:
        kinds[seat] = Counter()
        for line in _log(root, seat):
            if line.get("kind") != "decision":
                continue
            outcomes[line["record"]["outcome"]] += 1
            kind = line["input"]["trigger"]["kind"]
            kinds[seat][kind] += 1
            situation = line["input"]["situation"]
            if (kind in DAILY and situation.get("asleep_since") is not None) or kind in WITHDRAWN:
                asleep_or_walking.append((seat, kind, line["input"]["observation"]["at"]))
            if kind == "arrived" and situation.get("asleep_since") is not None:
                asleep_or_walking.append((seat, kind, line["input"]["observation"]["at"]))
            if line["record"]["outcome"] == "acted" and acted(line) == "walk-to":
                accepted_goes[seat] += 1
    handbacks = sum(
        [line for line in _log(root, seat) if line.get("kind") == "counters"][-1]["handbacks"]
        for seat in SEATS
    )
    return {
        "summary": summary,
        "flags": dict(flags),
        "owned_flags": {flag: flags[flag] for flag in OWNED if flags[flag]},
        "unexplained_sleeps": unexplained,
        "outcomes": dict(outcomes),
        "kinds": {seat: dict(counts) for seat, counts in kinds.items()},
        "asleep_or_walking": asleep_or_walking,
        "accepted_goes": dict(accepted_goes),
        "handbacks": handbacks,
        "fell_asleep": sum(1 for fact in facts if fact["event_type"] == "fell-asleep"),
    }


@pytest.mark.real_binary
def test_six_lm_people_live_two_normal_days_by_the_pre_registered_check(tmp_path: Path) -> None:
    scripts = _scripts()
    root = tmp_path / "daily"
    root.mkdir()
    _run(root, _config(root))
    found = check_day(root, scripts)
    (root / "found.json").write_text(json.dumps(found, indent=1), encoding="utf-8")
    print(f"[daily] {json.dumps(found)}", file=sys.stderr)
    summary = found["summary"]
    assert summary[5] == "valid", found
    assert not found["owned_flags"], found
    assert not found["unexplained_sleeps"], found
    assert found["fell_asleep"] >= len(SEATS) * DAYS - len(SEATS), (
        "nearly every LM person-day has a night"
    )
    for outcome in ("fell_back", "budget", "disconnected"):
        assert found["outcomes"].get(outcome, 0) == 0, found["outcomes"]
    assert found["handbacks"] == 0
    assert not found["asleep_or_walking"], found["asleep_or_walking"]
    for seat, counts in found["kinds"].items():
        for kind, ceiling in CEILING.items():
            assert counts.get(kind, 0) <= ceiling * DAYS + 1, (seat, kind, counts)
        assert counts.get("reached", 0) <= found["accepted_goes"].get(seat, 0), (seat, counts)


def _decision(at: int, outcome: str, action: str | None) -> dict[str, Any]:
    request = None if action is None else {"action_type": action}
    return {
        "kind": "decision",
        "input": {"observation": {"at": at}},
        "record": {"outcome": outcome, "request": request},
    }


def _fell_asleep(person: str, at: int) -> dict[str, Any]:
    return {
        "event_type": "fell-asleep",
        "at": at,
        "payload": {"payload": {"person": {"entity": person}}},
    }


def test_a_sleep_rule_decided_after_a_fallback_is_never_an_lm_sleep() -> None:
    """M14 (red team #825 C2): a consult that fell back lets `rule` put the person to bed through the same seat; that
    night must not count for the LM person-day."""
    logs = {
        "alice": [
            _decision(22 * 3600, "acted", "sleep"),
            _decision(DAYS * 86_400 + 22 * 3600, "fell_back", None),
            _decision(DAYS * 86_400 + 23 * 3600, "budget", "sleep"),
            _decision(DAYS * 86_400 + 23 * 3600 + 60, "acted", "walk-to"),
        ]
    }
    slept = {"101": lm_sleeps(logs)}
    assert slept == {"101": [22 * 3600]}
    facts = [
        _fell_asleep("101", 22 * 3600 + 30),
        _fell_asleep("101", DAYS * 86_400 + 22 * 3600 + 30),
        _fell_asleep("101", DAYS * 86_400 + 23 * 3600),
        _fell_asleep("202", 22 * 3600),
    ]
    assert unexplained_sleeps(facts, slept) == [
        ("101", DAYS * 86_400 + 22 * 3600 + 30),
        ("101", DAYS * 86_400 + 23 * 3600),
    ]


if __name__ == "__main__":
    # Counterfactuals (ledger evidence, not CI): `python test_lockstep_daily_life.py <dir> off` runs the same session
    # with `daily_life = false` and prints the measurements; on the base revision the same entry measures the base.
    target = Path(sys.argv[1])
    target.mkdir(parents=True, exist_ok=False)
    _run(target, _config(target, daily_life=len(sys.argv) < 3 or sys.argv[2] != "off"))
    print(json.dumps(check_day(target, _scripts()), indent=1))

"""CC-b's integration checkpoint: `mineworld run --cognition` with a scripted polite-loop model (pr-conversation-closings
§9.2 B2, Gate 2 of §9.3: the real binary, the shipped `--lockstep` entry, no LLM).

Alice and Bob of Market Town are both LM seats (`lockstep_polite.py`): each answers every line spoken to it with a
thank-you, as round 1's luna pair did 973 times (design §1). Against the real world:

```text
(i)    fixed thank-yous: at most 5 consults per encounter, and each encounter is closed by the world by silence
       within gap + one stride of its last line (the repeat guard, G5)
(ii)   the same run stopped by a failing model inside an encounter and resumed equals the uninterrupted one (ARC-383):
       the guard reads the memory store, never process memory (M7)
(iii)  wording-varied thank-yous: the repeat guard does not see the loop (the known limit, pinned); with
       `consult_minutes = 11` no line later than 11 minutes into a conversation is consulted (D-CC-10)
```

Baseline without CC-b, measured once at CC-a's head `60542ebe5` with this scenario (ledger §14): see `BASELINE`.
"""

from __future__ import annotations

import json
import subprocess
import sys
import time
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import pytest
from binary import REPOSITORY, TIMEOUT_S, binary, mineworld
from test_lockstep_run import history, without_wall

TESTS = Path(__file__).resolve().parent
MARKET = "worlds/market-town"
GAP_S = 300
"""conversation's `gap` in Market Town (the pack's default; the world sets none)."""
STRIDE_S = 30
"""`run`'s lockstep step (`--step`, `LOCKSTEP_STEP`): an external seat is stepped every 30 world seconds."""
DECISIONS = """\
models:
  lm: { fallback: rule }
assign:
  - { seat: alice, model: lm }
  - { seat: bob, model: lm }
"""
SEATS = ("alice", "bob")
PARTNERS = "Alice Moreau,Bob Achterberg"
"""The two seats' labels as the prompt names them."""


@dataclass
class Lane:
    root: Path
    script: str = "lockstep_polite.py"
    """The scripted model's cognition process."""
    world: str | Path = MARKET
    _logs: dict[str, list[dict[str, Any]]] = field(
        default_factory=dict[str, list[dict[str, Any]]], repr=False
    )
    """Each seat's decision log since the last `run`: megabytes of JSON the checks read once per encounter."""

    @property
    def save(self) -> Path:
        return self.root / "save"

    @property
    def store(self) -> Path:
        return self.root / "store"

    def config(self, consult_minutes: int = 0) -> Path:
        decisions_yaml = self.root / "decisions.yaml"
        decisions_yaml.write_text(DECISIONS, encoding="utf-8")
        seats = self.root / "seats.json"
        seats.write_text(
            mineworld("decisions", self.world, "--decisions", decisions_yaml, "--json"),
            encoding="utf-8",
        )
        lines = [
            f"store = {json.dumps(str(self.store))}",
            f"decisions_json = {json.dumps(str(seats))}",
            "[recording]",
            'mode = "scripted"',
            "[tiers]",
            'social = "local"',
            "[backends.local]",
            'kind = "openai-compatible"',
            'base_url = "http://127.0.0.1:9/v1"',
            'model = "polite"',
            'structured_output = "none"',
            "[budgets]",
            "calls_per_wall_hour = 1000000",
            "tokens_per_wall_day = 1000000000",
            "[controller]",
            "feeling = false",
            f"consult_minutes = {consult_minutes}",
        ]
        path = self.root / "cognition.toml"
        path.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return path

    def run(self, days: int, config: Path, *entry: str, fails: bool = False) -> str:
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
            str(self.root / "decisions.yaml"),
            "--cognition",
            "--",
            sys.executable,
            str(TESTS / self.script),
            *(["--partners", PARTNERS] if self.script == "lockstep_polite.py" else []),
            *entry,
            "--lockstep",
            "--config",
            str(config),
        ]
        self._logs.clear()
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
            f"[closings] {days} day(s) in {time.monotonic() - started:.1f} s wall", file=sys.stderr
        )
        if fails:
            assert result.returncode != 0, "the run was to stop"
            return result.stderr
        if result.returncode != 0:
            raise RuntimeError(f"lockstep run exited {result.returncode}: {result.stderr[-4000:]}")
        return result.stdout

    def log(self, seat: str) -> list[dict[str, Any]]:
        """The seat's decision log, its rotated parts (`.1`, `.2`, ..., oldest highest) first."""
        if seat not in self._logs:
            self._logs[seat] = self._read_log(seat)
        return self._logs[seat]

    def _read_log(self, seat: str) -> list[dict[str, Any]]:
        path = self.store / f"{seat}.decisions.jsonl"
        rotated = sorted(path.parent.glob(f"{path.name}.*"), key=lambda p: -int(p.suffix[1:]))
        return [
            json.loads(line)
            for part in (*rotated, path)
            for line in part.read_text(encoding="utf-8").splitlines()
            if line
        ]

    def decisions(self, seat: str) -> list[dict[str, Any]]:
        return [line for line in self.log(seat) if line.get("kind") == "decision"]

    def counters(self, seat: str) -> dict[str, Any]:
        return [line for line in self.log(seat) if line.get("kind") == "counters"][-1]

    def facts(self) -> list[dict[str, Any]]:
        """Every fact Alice perceived (`mineworld perceived`), which holds every fact between the two seats; the
        save's `facts` table alone holds only the history after its last sealed block."""
        printed = mineworld(
            "perceived", self.world, "--save", self.save, "--person", "alice", "--json"
        )
        return [json.loads(line) for line in printed.splitlines() if line]


@dataclass(frozen=True)
class Encounter:
    """One conversation between the two LM seats, as the world ended it."""

    first: int
    last: int
    ended_at: int
    lines: int
    how: object


def entity_of(lane: Lane, seat: str) -> str:
    """The seat's person, as its own consults observed it (`observation.observer`)."""
    for decision in lane.decisions(seat):
        return str(decision["input"]["observation"]["observer"])
    raise AssertionError(f"{seat} was never consulted")


def encounters(lane: Lane) -> list[Encounter]:
    pair = {entity_of(lane, seat) for seat in SEATS}
    found: list[Encounter] = []
    for fact in lane.facts():
        if fact["event_type"] != "conversation-ended":
            continue
        body = fact["payload"]["payload"]
        if {body["speaker"]["entity"], body["listener"]["entity"]} != pair:
            continue
        found.append(
            Encounter(
                first=body["first_line_at"],
                last=body["last_line_at"],
                ended_at=fact["at"],
                lines=body["lines"],
                how=body.get("how"),
            )
        )
    return found


def heard_consults(lane: Lane, encounter: Encounter) -> list[int]:
    """The world seconds of the consults on a line one LM seat spoke to the other during `encounter`."""
    pair = {entity_of(lane, seat) for seat in SEATS}
    at: list[int] = []
    for seat in SEATS:
        for decision in lane.decisions(seat):
            trigger = decision["input"]["trigger"]
            heard = decision["input"]["observation"]["at"]
            if (
                trigger["kind"] == "spoken_to"
                and trigger["speaker"] in pair
                and encounter.first <= heard <= encounter.last + GAP_S
            ):
                at.append(heard)
    return sorted(at)


def longest_talk(lane: Lane) -> int:
    """World seconds from a `conversation-started` between the pair to the pair's last line before their next start,
    the longest such span: a conversation still running when the day ends counts too."""
    pair = {entity_of(lane, seat) for seat in SEATS}
    longest, since, last = 0, None, None
    for fact in lane.facts():
        body = fact["payload"]["payload"]
        if fact["event_type"] not in ("conversation-started", "spoke"):
            continue
        if {body["speaker"]["entity"], body["listener"]["entity"]} != pair:
            continue
        if fact["event_type"] == "conversation-started":
            since = fact["at"]
        elif since is not None:
            last = fact["at"]
            longest = max(longest, last - since)
    return longest


UNANSWERED_AT_MOST = 1
"""One-line encounters of the fixed-seed day (seed 7): measured one on the RP-a head (10:00:30, person 16 at 10:00:06);
a bound, so a change that leaves more opening lines unanswered fails here."""


def opening_line(lane: Lane, encounter: Encounter) -> tuple[str, str, dict[str, Any]]:
    """The encounter's first `spoke` between the pair: its speaker (the opener), its listener, and the fact."""
    pair = {entity_of(lane, seat) for seat in SEATS}
    for fact in lane.facts():
        body = fact["payload"]["payload"]
        if (
            fact["event_type"] == "spoke"
            and fact["at"] == encounter.first
            and {body["speaker"]["entity"], body["listener"]["entity"]} == pair
        ):
            return body["speaker"]["entity"], body["listener"]["entity"], fact
    raise AssertionError(f"no opening line at {encounter.first}")


def superseded_at_its_step(lane: Lane, listener: str, opener: str, line: dict[str, Any]) -> bool:
    """Whether the listener's seat superseded this very opening line: it was never consulted on it, and at its first step
    after the line (within one `--step`) it was consulted on another speaker's line instead (one trigger per step)."""
    seat = next(seat for seat in SEATS if entity_of(lane, seat) == listener)
    decisions = lane.decisions(seat)
    if any(d["input"]["trigger"].get("event") == line["id"] for d in decisions):
        return False
    return any(
        d["input"]["trigger"]["kind"] == "spoken_to"
        and d["input"]["trigger"]["speaker"] != opener
        and line["at"] <= d["input"]["observation"]["at"] <= line["at"] + STRIDE_S
        for d in decisions
    )


BASELINE = 5580
"""The two seats' consults in the fixed-loop day at CC-a's head `60542ebe5`, without CC-b (2 790 each; measured once,
2026-12-11, ledger §14.4): one conversation of 723 lines, 07:00 to 10:00, then the loop again until the day ended."""


@pytest.fixture(scope="module")
def fixed(tmp_path_factory: pytest.TempPathFactory) -> Lane:
    """The fixed-loop day, run once and only read: (i) checks it, and (ii) compares a stopped and resumed run with it."""
    lane = Lane(tmp_path_factory.mktemp("closings") / "fixed")
    lane.root.mkdir()
    lane.run(1, lane.config())
    return lane


@pytest.mark.real_binary
def test_a_fixed_polite_loop_costs_at_most_five_consults_and_the_world_closes_it_by_silence(
    fixed: Lane,
) -> None:
    lane = fixed
    met = encounters(lane)
    assert met, "Alice and Bob talked at least once"
    for encounter in met:
        consults = heard_consults(lane, encounter)
        assert len(consults) <= 5, (encounter, consults)
        assert encounter.how == "silence", encounter
        assert encounter.ended_at <= encounter.last + GAP_S + 1 + STRIDE_S, encounter
    # A loop needs both seats to speak. Since RP-a (world-time walking, ARC-391) a third person can reach Bob first:
    # Alice's greeting then shares Bob's step with that person's line, Bob answers the other (one trigger per step),
    # Alice's line is superseded, and the encounter is a single unanswered line that silence closes with no repeat
    # to suppress (seed 7: 10:00:30, person 16 at 10:00:06). Each such encounter is attributed to the superseded
    # trigger of its own opening line, and their number is bounded for the fixed seed.
    loops = [encounter for encounter in met if encounter.lines >= 2]
    single = [encounter for encounter in met if encounter.lines < 2]
    assert loops, "Alice and Bob looped at least once"
    assert len(single) <= UNANSWERED_AT_MOST, (single, "seed 7 measured one")
    repeats = sum(lane.counters(seat)["suppressed_repeat"] for seat in SEATS)
    assert repeats >= len(loops), "each loop ended because a repeated line was not consulted"
    for encounter in single:
        opener, listener, line = opening_line(lane, encounter)
        assert superseded_at_its_step(lane, listener, opener, line), (encounter, opener, line)
    spent = sum(lane.counters(seat)["consults"] for seat in SEATS)
    assert spent < BASELINE // 10, (spent, BASELINE)
    total = sum(len(heard_consults(lane, e)) for e in met)
    print(
        f"[closings] {len(met)} encounters, {total} consults on the pair's lines", file=sys.stderr
    )


@pytest.mark.real_binary
def test_a_run_stopped_inside_an_encounter_resumes_into_the_same_history(
    tmp_path: Path, fixed: Lane
) -> None:
    whole, stopped = fixed, Lane(tmp_path / "stopped")
    stopped.root.mkdir()
    # Bob is asked about Alice's first thank-you (the encounter's third line); the stop falls before he hears her
    # second, the fifth line, which the guard suppresses as a repeat: the resumed seat must find her first in its
    # memory store, never in process memory (M7).
    said = stopped.run(
        1,
        stopped.config(),
        "--fail-when",
        "Alice Moreau said to me: <<<heard>>>Thank you, Bob Achterberg.",
        fails=True,
    )
    assert "the cognition process stopped the run" in said, said[-2000:]
    resumed = stopped.run(1, stopped.config())
    assert "resumed" in resumed
    assert history(stopped.save) == history(whole.save), "the resumed run is the uninterrupted one"
    for seat in SEATS:
        assert [without_wall(d) for d in stopped.decisions(seat)] == [
            without_wall(d) for d in whole.decisions(seat)
        ]


@pytest.mark.real_binary
def test_a_wording_varied_loop_escapes_the_repeat_guard_and_the_budget_bounds_it(
    tmp_path: Path,
) -> None:
    free, budgeted = Lane(tmp_path / "free"), Lane(tmp_path / "budgeted")
    for lane in (free, budgeted):
        lane.root.mkdir()
    # The talk must pass 660 s. Two seats answer at each line's end (ARC-398), about 2 s a line (300 lines took 599 s), so
    # 400 lines take about 800 s. Without `--hush-at` the loop fills the day and shows no more. No budget here: only the
    # loop decides whether the talk gets there.
    free.run(1, free.config(), "--varied", "--hush-at", "400")
    budgeted.run(1, budgeted.config(consult_minutes=11), "--varied")
    assert longest_talk(free) > 11 * 60, (
        "the known limit: without the budget the varied loop runs past 11 minutes"
    )
    assert sum(free.counters(seat)["suppressed_repeat"] for seat in SEATS) == 0, (
        "the repeat guard saw none of it"
    )
    # The varied phrasing follows the line count G3 shows; after the day's retention pass memory no longer holds the
    # conversation's start (D-b7), G3 is gone, the phrasing repeats, and the repeat guard ends the loop then.
    for encounter in encounters(budgeted):
        consults = heard_consults(budgeted, encounter)
        assert all(at - encounter.first <= 11 * 60 + STRIDE_S for at in consults), (
            encounter,
            consults,
        )
        assert encounter.how == "silence", encounter
    assert sum(budgeted.counters(seat)["suppressed_budget"] for seat in SEATS) >= 1


@pytest.mark.real_binary
def test_an_end_answer_is_a_farewell_the_world_accepts_and_the_parted_partner_is_not_consulted(
    tmp_path: Path,
) -> None:
    """G1 and G4 on the real path: a seat answers `end` with a goodbye once a conversation holds 3 lines; the world
    states `conversation-ended { farewell }`, and the partner's goodbye line costs it no consult (`closed`)."""
    lane = Lane(tmp_path / "farewell")
    lane.root.mkdir()
    lane.run(1, lane.config(), "--end-at", "3")
    farewells = [e for e in encounters(lane) if "farewell" in json.dumps(e.how)]
    assert farewells, [e.how for e in encounters(lane)]
    assert all(e.lines == 4 for e in farewells), "3 lines, then the goodbye as the fourth"
    on_goodbye = [
        decision
        for seat in SEATS
        for decision in lane.decisions(seat)
        if decision["input"]["trigger"]["words"].startswith("Goodbye")
    ]
    assert not on_goodbye, "no consult was spent on a line from a partner who had taken leave"
    # A seat stepped at a line's end (ARC-398) can be holding the goodbye when the world parts the pair: it is then
    # dropped from the hold instead of suppressed on arrival. Either way it is counted, and cost nothing (above).
    unconsulted = ("suppressed_closed", "dropped_held")
    counted = sum(lane.counters(seat).get(name, 0) for seat in SEATS for name in unconsulted)
    assert counted >= len(farewells)

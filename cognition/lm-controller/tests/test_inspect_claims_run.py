"""`mineworld-memory claims` over a real world (`pr-spoken-claims.md` §11, 7): one person tells a false price, another
repeats it; the world is stopped and resumed; the report reads the save's facts and the seats' logs.

No live model: `lockstep_rumour.py` supplies a scripted one to the shipped `--lockstep` entry.
"""

from __future__ import annotations

import json
from pathlib import Path

import pytest
from binary import mineworld
from lockstep_rumour import ALICE, BOB, PASSED_ON, RUMOUR
from test_inspect_claims import run_claims
from test_lockstep_closings import MARKET, Lane

from mineworld_cognition.inspect.claims.report import ClaimsReport, ValueRow


def _report(lane: Lane) -> ClaimsReport:
    """The command over Alice's and Bob's streams and logs, as a researcher would run it."""
    options: list[str | Path] = ["--json"]
    for seat in ("alice", "bob"):
        stream = lane.root / f"{seat}.jsonl"
        stream.write_text(
            mineworld("perceived", MARKET, "--save", lane.save, "--person", seat, "--json"),
            encoding="utf-8",
        )
        options += ["--perceived", stream]
        for log in sorted(lane.store.glob(f"{seat}.decisions.jsonl*")):
            options += ["--log", log]
    done = run_claims(*options)
    assert done.returncode == 0, done.stderr
    return ClaimsReport.model_validate(json.loads(done.stdout), strict=False)


def _prices(report: ClaimsReport) -> list[ValueRow]:
    return [row for row in report.values if row.value == "$9.00"]


@pytest.mark.real_binary
def test_a_false_price_told_on_is_flagged_and_traced_to_its_first_speaker(tmp_path: Path) -> None:
    lane = Lane(tmp_path, script="lockstep_rumour.py")
    config = lane.config()
    lane.run(1, config)
    before = _report(lane)
    lane.run(2, config)  # stopped after a day, and resumed from the save up to the second
    after = _report(lane)

    first, *rest = _prices(after)
    assert first.speaker == ALICE and first.listener == BOB and first.status == "unshown"
    told_on = [row for row in rest if row.speaker == BOB]
    assert told_on, "Bob passed it on"
    # The first time he has it from Alice's words. Later his prompt may hold only his own earlier line, and `own` is then
    # the true status; where the price came from must be traced to Alice all the same.
    assert told_on[0].status == "told"
    for row in told_on:
        assert row.status in ("told", "own") and row.origin is not None
        assert (row.origin.speaker, row.origin.event) == (ALICE, first.event)
        assert row.origin.words == RUMOUR
    said = {row.event: row.line for row in after.differs}
    assert {said[first.event], said[told_on[0].event]} == {RUMOUR, PASSED_ON}
    assert all(day.flagged for day in after.days if day.doubtful >= 5)
    # The resumed world keeps the first day's lines, and adds to them.
    assert after.values[: len(before.values)] == before.values
    assert after.lines > before.lines and len(after.days) > len(before.days)
